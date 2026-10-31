use super::*;
use std::io;

struct Column(&'static str, Type, Option<Vec<u8>>);

#[test]
fn postgres_null_bind_accepts_server_parameter_types_without_writing_bytes() {
    let values = postgres_values(&[JsonValue::Null]).unwrap();
    for kind in [
        Type::BOOL,
        Type::INT2,
        Type::INT4,
        Type::INT8,
        Type::FLOAT4,
        Type::FLOAT8,
        Type::BYTEA,
        Type::TEXT,
        Type::VARCHAR,
        Type::DATE,
        Type::NUMERIC,
        Type::UUID,
        Type::JSONB,
        Type::INT4_ARRAY,
    ] {
        let mut output = bytes::BytesMut::from(b"prefix".as_slice());
        let result = values[0].to_sql_checked(&kind, &mut output);
        assert!(
            matches!(result, Ok(postgres::types::IsNull::Yes)),
            "NULL bind refused {kind}"
        );
        assert_eq!(output.as_ref(), b"prefix");
    }
}

#[test]
fn postgres_null_bind_does_not_weaken_nonnull_parameter_types() {
    for (value, kind, expected) in [
        (JsonValue::from(true), Type::BOOL, vec![1]),
        (
            JsonValue::from(42),
            Type::INT8,
            42i64.to_be_bytes().to_vec(),
        ),
        (
            JsonValue::from(1.5),
            Type::FLOAT8,
            1.5f64.to_be_bytes().to_vec(),
        ),
        (JsonValue::from("text"), Type::TEXT, b"text".to_vec()),
    ] {
        let values = postgres_values(&[value]).unwrap();
        let mut output = bytes::BytesMut::new();
        assert!(matches!(
            values[0].to_sql_checked(&kind, &mut output),
            Ok(postgres::types::IsNull::No)
        ));
        assert_eq!(output.as_ref(), expected.as_slice());
    }
    for (value, kind) in [
        (JsonValue::from("text"), Type::INT8),
        (JsonValue::from(42), Type::BOOL),
        (JsonValue::from(true), Type::TEXT),
    ] {
        let values = postgres_values(&[value]).unwrap();
        let mut output = bytes::BytesMut::new();
        assert!(values[0].to_sql_checked(&kind, &mut output).is_err());
        assert!(output.is_empty());
    }
    assert!(postgres_values(&[serde_json::json!([])]).is_err());
    assert!(postgres_values(&[serde_json::json!({})]).is_err());
    assert!(postgres_values(&[JsonValue::from(u64::MAX)]).is_err());
}

fn packet(stream: &mut TcpStream, tag: u8, body: &[u8]) -> io::Result<()> {
    stream.write_all(&[tag])?;
    stream.write_all(&((body.len() + 4) as u32).to_be_bytes())?;
    stream.write_all(body)
}

fn payload(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut length = [0; 4];
    stream.read_exact(&mut length)?;
    let length = u32::from_be_bytes(length) as usize;
    if !(4..=65536).contains(&length) {
        return Err(io::Error::other("invalid fixture packet length"));
    }
    let mut body = vec![0; length - 4];
    stream.read_exact(&mut body)?;
    Ok(body)
}

// A bounded loopback protocol peer exercises the real postgres Row decoder,
// not SQL execution or a production PostgreSQL server.
fn query_fixture(columns: Vec<Column>) -> Result<String, RuntimeError> {
    with_postgres_fixture(columns, vec![], |database| {
        database_query(database, "SELECT fixture", "[]")
    })
}

fn with_postgres_fixture<T>(
    columns: Vec<Column>,
    parameter_types: Vec<Type>,
    operation: impl FnOnce(&DatabaseValue) -> Result<T, RuntimeError>,
) -> Result<T, RuntimeError> {
    with_postgres_command(columns, parameter_types, b"SELECT 1\0".to_vec(), operation)
}

fn with_postgres_command<T>(
    columns: Vec<Column>,
    parameter_types: Vec<Type>,
    command_tag: Vec<u8>,
    operation: impl FnOnce(&DatabaseValue) -> Result<T, RuntimeError>,
) -> Result<T, RuntimeError> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || -> io::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => return Err(error),
            }
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let startup = payload(&mut stream)?;
        if !startup.starts_with(&196608u32.to_be_bytes()) {
            return Err(io::Error::other("expected protocol 3 startup"));
        }
        packet(&mut stream, b'R', &0u32.to_be_bytes())?;
        packet(&mut stream, b'S', b"server_version\x0016.0\0")?;
        packet(&mut stream, b'S', b"client_encoding\0UTF8\0")?;
        packet(&mut stream, b'Z', b"I")?;
        let returns_row = !columns.is_empty();
        let mut description = (columns.len() as u16).to_be_bytes().to_vec();
        let mut data = (columns.len() as u16).to_be_bytes().to_vec();
        for Column(name, kind, value) in &columns {
            description.extend_from_slice(name.as_bytes());
            description.push(0);
            description.extend_from_slice(&0u32.to_be_bytes());
            description.extend_from_slice(&0i16.to_be_bytes());
            description.extend_from_slice(&kind.oid().to_be_bytes());
            description.extend_from_slice(&(-1i16).to_be_bytes());
            description.extend_from_slice(&(-1i32).to_be_bytes());
            description.extend_from_slice(&0i16.to_be_bytes());
            match value {
                Some(value) => {
                    data.extend_from_slice(&(value.len() as i32).to_be_bytes());
                    data.extend_from_slice(value);
                }
                None => data.extend_from_slice(&(-1i32).to_be_bytes()),
            }
        }
        let mut executed = false;
        let mut parameter_description = (parameter_types.len() as u16).to_be_bytes().to_vec();
        for kind in parameter_types {
            parameter_description.extend_from_slice(&kind.oid().to_be_bytes());
        }
        for _ in 0..32 {
            let mut tag = [0];
            match stream.read_exact(&mut tag) {
                Err(error) if executed && error.kind() == io::ErrorKind::UnexpectedEof => {
                    return Ok(());
                }
                result => result?,
            }
            let _body = payload(&mut stream)?;
            match tag[0] {
                b'P' => packet(&mut stream, b'1', &[])?,
                b'D' => {
                    packet(&mut stream, b't', &parameter_description)?;
                    if returns_row {
                        packet(&mut stream, b'T', &description)?;
                    } else {
                        packet(&mut stream, b'n', &[])?;
                    }
                }
                b'B' => packet(&mut stream, b'2', &[])?,
                b'E' => {
                    if returns_row {
                        packet(&mut stream, b'D', &data)?;
                    }
                    packet(&mut stream, b'C', &command_tag)?;
                    executed = true;
                }
                b'S' => packet(&mut stream, b'Z', b"I")?,
                b'C' => packet(&mut stream, b'3', &[])?,
                b'H' => {}
                b'X' if executed => return Ok(()),
                _ => return Err(io::Error::other("unexpected fixture message")),
            }
        }
        Err(io::Error::other("fixture message budget exceeded"))
    });
    let database = database_open(&format!(
        "postgres://fixture@{address}/fixture?sslmode=disable&connect_timeout=2"
    ))
    .unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| operation(&database)));
    server.join().unwrap().unwrap();
    match result {
        Ok(result) => result,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

fn checkout_fixture(columns: Vec<Column>) -> Result<String, RuntimeError> {
    with_postgres_fixture(columns, vec![Type::TEXT, Type::TEXT], |database| {
        database_checkout_details(database, "order-1", "customer-1")
    })
}

fn execute_count_fixture(count: u64) -> Result<usize, RuntimeError> {
    with_postgres_command(
        vec![],
        vec![],
        format!("UPDATE {count}\0").into_bytes(),
        |database| database_execute(database, "UPDATE fixture SET value = 1", "[]"),
    )
}

#[test]
fn postgres_affected_count_refuses_values_that_would_wrap_language_numbers() {
    for count in [i64::MAX as u64 + 1, u64::MAX] {
        let result = execute_count_fixture(count);
        assert!(
            result.is_err(),
            "affected count would wrap at the language Number boundary"
        );
        assert_eq!(
            result.unwrap_err().message,
            "database affected-row count exceeds the supported range"
        );
    }
}

#[test]
fn postgres_affected_count_preserves_zero_positive_and_supported_boundary() {
    let maximum = (i64::MAX as u64).min(usize::MAX as u64);
    for count in [0, 1, maximum] {
        assert_eq!(execute_count_fixture(count).unwrap(), count as usize);
    }
}

#[test]
fn database_affected_count_accumulation_checks_host_and_language_ranges() {
    let maximum = (i64::MAX as u64).min(usize::MAX as u64) as usize;
    assert_eq!(database_add_affected_count(0, 0).unwrap(), 0);
    assert_eq!(database_add_affected_count(1, 2).unwrap(), 3);
    assert_eq!(
        database_add_affected_count(maximum - 1, 1).unwrap(),
        maximum
    );
    assert!(database_add_affected_count(maximum, 1).is_err());
    assert!(database_add_affected_count(usize::MAX, 1).is_err());
    assert!(database_affected_count(u64::MAX).is_err());
    assert_eq!(database_affected_count(maximum as u64).unwrap(), maximum);
}

fn count_fixture(column: Column, index: usize) -> Result<usize, RuntimeError> {
    with_postgres_fixture(vec![column], vec![], |database| {
        let mut client = postgres_client(database)?;
        let rows = client
            .query("SELECT fixture", &[])
            .map_err(postgres_value_error)?;
        postgres_required_count(&rows[0], index)
    })
}

#[test]
fn postgres_reservation_counts_refuse_invalid_required_values_without_panicking() {
    for column in [
        Column("count", Type::INT8, None),
        Column("count", Type::TEXT, Some(b"1".to_vec())),
        Column("count", Type::INT8, Some(vec![1])),
    ] {
        let error = count_fixture(column, 0).unwrap_err();
        assert!(error.message.starts_with("PostgreSQL column read failed:"));
    }
    assert!(
        count_fixture(
            Column("count", Type::INT8, Some(1i64.to_be_bytes().to_vec())),
            1
        )
        .is_err()
    );
}

#[test]
fn postgres_reservation_counts_refuse_negative_values_instead_of_wrapping() {
    for value in [-1i64, i64::MIN] {
        let error = count_fixture(
            Column("count", Type::INT8, Some(value.to_be_bytes().to_vec())),
            0,
        )
        .unwrap_err();
        assert_eq!(
            error.message,
            "PostgreSQL count result is outside the supported non-negative range"
        );
    }
}

#[test]
fn postgres_reservation_counts_preserve_zero_positive_and_platform_bounds() {
    for value in [0i64, 1, i64::MAX] {
        let result = count_fixture(
            Column("count", Type::INT8, Some(value.to_be_bytes().to_vec())),
            0,
        );
        match usize::try_from(value) {
            Ok(expected) => assert_eq!(result.unwrap(), expected),
            Err(_) => assert!(result.is_err()),
        }
    }
}

fn required_column_fixture<T: postgres::types::FromSqlOwned>(
    column: Column,
    index: usize,
) -> Result<T, RuntimeError> {
    with_postgres_fixture(vec![column], vec![], |database| {
        let mut client = postgres_client(database)?;
        let rows = client
            .query("SELECT fixture", &[])
            .map_err(postgres_value_error)?;
        postgres_required_column(&rows[0], index)
    })
}

#[test]
fn postgres_commerce_required_strings_refuse_null_wrong_type_and_invalid_bytes() {
    for column in [
        Column("required", Type::TEXT, None),
        Column("required", Type::INT8, Some(1i64.to_be_bytes().to_vec())),
        Column("required", Type::TEXT, Some(vec![255])),
    ] {
        let error = required_column_fixture::<String>(column, 0).unwrap_err();
        assert!(error.message.starts_with("PostgreSQL column read failed:"));
    }
}

#[test]
fn postgres_commerce_required_integers_refuse_null_wrong_type_and_malformed_bytes() {
    for column in [
        Column("required", Type::INT8, None),
        Column("required", Type::TEXT, Some(b"1".to_vec())),
        Column("required", Type::INT8, Some(vec![1])),
    ] {
        let error = required_column_fixture::<i64>(column, 0).unwrap_err();
        assert!(error.message.starts_with("PostgreSQL column read failed:"));
    }
}

#[test]
fn postgres_commerce_required_columns_preserve_values_and_refuse_missing_indices() {
    for value in [i64::MIN, 0, i64::MAX] {
        assert_eq!(
            required_column_fixture::<i64>(
                Column("value", Type::INT8, Some(value.to_be_bytes().to_vec())),
                0
            )
            .unwrap(),
            value
        );
    }
    for value in ["", "currency", "雪"] {
        assert_eq!(
            required_column_fixture::<String>(
                Column("value", Type::TEXT, Some(value.as_bytes().to_vec())),
                0
            )
            .unwrap(),
            value
        );
    }
    assert!(
        required_column_fixture::<i64>(
            Column("value", Type::INT8, Some(1i64.to_be_bytes().to_vec())),
            1
        )
        .is_err()
    );
    assert!(
        required_column_fixture::<String>(Column("value", Type::TEXT, Some(vec![])), 1).is_err()
    );
}

#[test]
fn postgres_checkout_result_decode_errors_are_returned_without_panicking() {
    for columns in [
        vec![
            Column("id", Type::TEXT, None),
            Column(
                "total_cents",
                Type::INT8,
                Some(100i64.to_be_bytes().to_vec()),
            ),
        ],
        vec![
            Column("id", Type::INT8, Some(1i64.to_be_bytes().to_vec())),
            Column(
                "total_cents",
                Type::INT8,
                Some(100i64.to_be_bytes().to_vec()),
            ),
        ],
        vec![
            Column("id", Type::TEXT, Some(b"order-1".to_vec())),
            Column("total_cents", Type::INT8, None),
        ],
        vec![
            Column("id", Type::TEXT, Some(b"order-1".to_vec())),
            Column("total_cents", Type::TEXT, Some(b"100".to_vec())),
        ],
        vec![
            Column("id", Type::TEXT, Some(b"order-1".to_vec())),
            Column("total_cents", Type::INT8, Some(vec![1])),
        ],
    ] {
        let error = checkout_fixture(columns).unwrap_err();
        assert!(
            error.message.starts_with("PostgreSQL column read failed:"),
            "{}",
            error.message
        );
    }
}

#[test]
fn postgres_checkout_result_valid_amount_and_json_escaping_are_preserved() {
    let rows = checkout_fixture(vec![
        Column("id", Type::TEXT, Some("order-\"雪".as_bytes().to_vec())),
        Column(
            "total_cents",
            Type::INT8,
            Some(123i64.to_be_bytes().to_vec()),
        ),
    ])
    .unwrap();
    assert_eq!(
        serde_json::from_str::<JsonValue>(&rows).unwrap(),
        serde_json::json!({"orderId":"order-\"雪","amount":123})
    );
}

#[test]
fn postgres_checkout_result_nonpositive_amounts_remain_refused() {
    for amount in [0i64, -1, i64::MIN] {
        let error = checkout_fixture(vec![
            Column("id", Type::TEXT, Some(b"order-1".to_vec())),
            Column(
                "total_cents",
                Type::INT8,
                Some(amount.to_be_bytes().to_vec()),
            ),
        ])
        .unwrap_err();
        assert_eq!(
            error.message,
            "checkout order amount must be greater than zero"
        );
    }
}

#[test]
fn postgres_result_nulls_remain_json_null_for_each_supported_type() {
    for kind in [
        Type::BOOL,
        Type::INT2,
        Type::INT4,
        Type::INT8,
        Type::FLOAT4,
        Type::FLOAT8,
        Type::BYTEA,
        Type::TEXT,
        Type::VARCHAR,
        Type::BPCHAR,
        Type::NAME,
    ] {
        let result = query_fixture(vec![Column("value", kind.clone(), None)]);
        assert_eq!(
            result.unwrap_or_else(|error| panic!("{kind}: {}", error.message)),
            r#"[{"value":null}]"#
        );
    }
}

#[test]
fn postgres_result_nonnull_values_keep_native_decoding() {
    let columns = vec![
        Column("boolean", Type::BOOL, Some(vec![1])),
        Column("small", Type::INT2, Some((-123i16).to_be_bytes().to_vec())),
        Column("integer", Type::INT4, Some(i32::MIN.to_be_bytes().to_vec())),
        Column("big", Type::INT8, Some(i64::MAX.to_be_bytes().to_vec())),
        Column("single", Type::FLOAT4, Some(1.25f32.to_be_bytes().to_vec())),
        Column(
            "double",
            Type::FLOAT8,
            Some((-2.5f64).to_be_bytes().to_vec()),
        ),
        Column("blob", Type::BYTEA, Some(vec![0, 255])),
        Column("empty_blob", Type::BYTEA, Some(vec![])),
        Column("text", Type::TEXT, Some("雪".as_bytes().to_vec())),
        Column("empty", Type::TEXT, Some(vec![])),
        Column("null", Type::INT4, None),
    ];
    let rows: JsonValue = serde_json::from_str(&query_fixture(columns).unwrap()).unwrap();
    assert_eq!(
        rows,
        serde_json::json!([{"boolean":true,"small":-123,"integer":i32::MIN,"big":i64::MAX,
        "single":1.25,"double":-2.5,"blob":"base64:AP8=","empty_blob":"base64:","text":"雪","empty":"","null":null}])
    );
}

#[test]
fn postgres_result_null_support_does_not_mask_decode_or_type_errors() {
    for column in [
        Column("bad", Type::INT4, Some(vec![1])),
        Column("bad", Type::TEXT, Some(vec![255])),
        Column("bad", Type::NUMERIC, None),
    ] {
        assert!(query_fixture(vec![column]).is_err());
    }
    assert!(
        query_fixture(vec![
            Column("id", Type::INT4, Some(1i32.to_be_bytes().to_vec())),
            Column("id", Type::INT4, Some(2i32.to_be_bytes().to_vec()))
        ])
        .is_err()
    );
}

#[test]
fn postgres_result_nonfinite_floats_are_not_silently_encoded_as_null() {
    let mut cases = Vec::new();
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        cases.push(Column(
            "number",
            Type::FLOAT4,
            Some(value.to_be_bytes().to_vec()),
        ));
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        cases.push(Column(
            "number",
            Type::FLOAT8,
            Some(value.to_be_bytes().to_vec()),
        ));
    }
    for column in cases {
        let result = query_fixture(vec![
            Column("earlier", Type::INT4, Some(7i32.to_be_bytes().to_vec())),
            Column("missing", Type::FLOAT8, None),
            column,
        ]);
        assert!(
            result.is_err(),
            "non-finite PostgreSQL result became JSON null"
        );
        assert_eq!(
            result.unwrap_err().message,
            "PostgreSQL real result is not a finite JSON number"
        );
    }
}

#[test]
fn postgres_result_real_conversion_preserves_finite_bits_and_actual_null() {
    for value in [
        f64::MIN,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        0.0,
        -0.0,
        f64::from(f32::MIN),
        f64::from(f32::MAX),
        f64::from(f32::from_bits(1)),
    ] {
        assert_eq!(
            postgres_json_real(Some(value))
                .unwrap()
                .as_f64()
                .unwrap()
                .to_bits(),
            value.to_bits()
        );
    }
    assert_eq!(postgres_json_real(None).unwrap(), JsonValue::Null);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(postgres_json_real(Some(value)).is_err());
    }
}

#[test]
fn postgres_result_finite_float_boundaries_and_sql_nulls_are_preserved() {
    for value in [
        f64::MIN,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        0.0,
        -0.0,
    ] {
        let rows = query_fixture(vec![
            Column("number", Type::FLOAT8, Some(value.to_be_bytes().to_vec())),
            Column("missing", Type::FLOAT8, None),
        ])
        .unwrap();
        assert_eq!(
            rows,
            serde_json::json!([{"number":value,"missing":null}]).to_string()
        );
    }
    for value in [
        f32::MIN,
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
        0.0,
        -0.0,
    ] {
        let rows = query_fixture(vec![
            Column("number", Type::FLOAT4, Some(value.to_be_bytes().to_vec())),
            Column("missing", Type::FLOAT4, None),
        ])
        .unwrap();
        assert_eq!(
            rows,
            serde_json::json!([{"number":f64::from(value),"missing":null}]).to_string()
        );
    }
    for kind in [Type::FLOAT4, Type::FLOAT8] {
        assert!(query_fixture(vec![Column("bad", kind, Some(vec![1]))]).is_err());
    }
}
