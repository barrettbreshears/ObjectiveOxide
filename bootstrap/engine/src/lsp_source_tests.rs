use super::*;

fn request_source(workspace: &LspWorkspace, line: &str, path: &str) -> Result<String, String> {
    let request = lsp_request::Request::parse(line).map_err(str::to_owned)?;
    lsp_request_source(workspace, &request, path)
}

#[test]
fn stored_and_query_path_budgets_preserve_state_and_refuse_before_disk_io() {
    let mut workspace = LspWorkspace::default();
    let exact = "\u{00e9}".repeat(lsp_request::MAX_PATH_BYTES / 2);
    lsp_store_document(&mut workspace, exact.clone(), "fn main() {}".into()).unwrap();
    assert_eq!(
        request_source(&workspace, "{}", &exact).unwrap(),
        "fn main() {}"
    );
    let oversized = format!("{exact}x");
    let error =
        lsp_store_document(&mut workspace, oversized.clone(), "not admitted".into()).unwrap_err();
    assert_eq!(error, "editor path exceeds 4096 byte limit");
    assert_eq!(workspace.documents.len(), 1);
    assert_eq!(workspace.documents[&exact], "fn main() {}");
    assert_eq!(
        request_source(&workspace, "{}", &oversized).unwrap_err(),
        error
    );
    lsp_store_document(&mut workspace, exact.clone(), "fn updated() {}".into()).unwrap();
    assert_eq!(workspace.documents[&exact], "fn updated() {}");
}

#[test]
fn snapshot_path_limits_apply_to_package_and_open_keys_before_source_reads() {
    let exact = "a".repeat(lsp_request::MAX_PATH_BYTES);
    let oversized = format!("{exact}x");
    let mut workspace = LspWorkspace::default();
    let package = PackageManifest {
        sources: vec![oversized.clone()],
        ..PackageManifest::default()
    };
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package)).unwrap_err(),
        "editor path exceeds 4096 byte limit"
    );
    workspace.documents.insert(oversized.clone(), String::new());
    assert!(lsp_workspace_sources_for_package(&workspace, None).is_err());
    workspace.documents.remove(&oversized);
    lsp_store_document(&mut workspace, exact.clone(), String::new()).unwrap();
    let package = PackageManifest {
        sources: vec![exact.clone()],
        ..PackageManifest::default()
    };
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package)).unwrap(),
        [(exact, String::new())]
    );
}

#[test]
fn stored_workspace_count_limit_allows_replacement_and_close_recovery() {
    let mut workspace = LspWorkspace::default();
    for index in 0..MAX_LSP_WORKSPACE_DOCUMENTS {
        lsp_store_document(&mut workspace, format!("{index}.oox"), String::new()).unwrap();
    }
    assert!(
        lsp_store_document(&mut workspace, "extra.oox".into(), String::new())
            .unwrap_err()
            .contains("256 document")
    );
    lsp_store_document(&mut workspace, "0.oox".into(), "fn main() {}".into()).unwrap();
    let snapshot = lsp_workspace_sources_for_package(&workspace, None).unwrap();
    assert_eq!(snapshot.len(), MAX_LSP_WORKSPACE_DOCUMENTS);
    assert!(snapshot.windows(2).all(|pair| pair[0].0 < pair[1].0));
    handle_lsp_request_with_workspace(&mut workspace, r#"{"method":"didClose","path":"0.oox"}"#);
    lsp_store_document(&mut workspace, "extra.oox".into(), String::new()).unwrap();
    assert_eq!(workspace.documents.len(), MAX_LSP_WORKSPACE_DOCUMENTS);
}

#[test]
fn workspace_byte_budget_is_exact_for_snapshots_and_state_preserving_updates() {
    let mut workspace = LspWorkspace::default();
    let exact = "é".repeat(MAX_LSP_DOCUMENT_BYTES / 2);
    for index in 0..16 {
        lsp_store_document(&mut workspace, format!("{index}.oox"), exact.clone()).unwrap();
    }
    let snapshot = lsp_workspace_sources_for_package(&workspace, None).unwrap();
    assert_eq!(
        snapshot.iter().map(|(_, text)| text.len()).sum::<usize>(),
        MAX_LSP_WORKSPACE_BYTES
    );
    drop(snapshot);
    assert!(
        lsp_store_document(&mut workspace, "extra.oox".into(), "x".into())
            .unwrap_err()
            .contains("33554432 source byte")
    );
    lsp_store_document(&mut workspace, "0.oox".into(), exact.clone()).unwrap();
    lsp_store_document(
        &mut workspace,
        "0.oox".into(),
        exact[..exact.len() - 2].into(),
    )
    .unwrap();
    lsp_store_document(&mut workspace, "extra.oox".into(), "é".into()).unwrap();
    assert!(lsp_store_document(&mut workspace, "extra.oox".into(), "abc".into()).is_err());
    assert_eq!(workspace.documents["extra.oox"], "é");
    let package = PackageManifest {
        sources: vec!["extra.oox".into(); 257],
        ..PackageManifest::default()
    };
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package))
            .unwrap()
            .len(),
        17
    );
    let package = PackageManifest {
        sources: (0..257).map(|i| format!("missing-{i}.oox")).collect(),
        ..PackageManifest::default()
    };
    assert!(
        lsp_workspace_sources_for_package(&LspWorkspace::default(), Some(&package))
            .unwrap_err()
            .contains("256 document")
    );
}

#[test]
fn workspace_snapshot_disk_refusal_is_not_silently_omitted_and_open_sources_override() {
    let root = env::temp_dir().join(format!(
        "oxide-editor-scan-{}-{:032x}",
        process::id(),
        rand::random::<u128>()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join("source.oox");
    let name = path.to_str().unwrap().to_owned();
    let package = PackageManifest {
        sources: vec![name.clone()],
        ..PackageManifest::default()
    };
    let mut workspace = LspWorkspace::default();
    assert!(lsp_workspace_sources_for_package(&workspace, Some(&package)).is_err());
    fs::write(&path, [0xff]).unwrap();
    assert!(lsp_workspace_sources_for_package(&workspace, Some(&package)).is_err());
    fs::File::create(&path)
        .unwrap()
        .set_len(MAX_LSP_DOCUMENT_BYTES as u64 + 1)
        .unwrap();
    assert!(lsp_workspace_sources_for_package(&workspace, Some(&package)).is_err());
    lsp_store_document(&mut workspace, name.clone(), "fn helper() {}".into()).unwrap();
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package)).unwrap(),
        [(name.clone(), "fn helper() {}".into())]
    );
    workspace.documents.remove(&name);
    fs::write(&path, "fn recovered() {}\n").unwrap();
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package)).unwrap(),
        [(name, "fn recovered() {}\n".into())]
    );
    for index in 0..16 {
        lsp_store_document(
            &mut workspace,
            format!("memory-{index}.oox"),
            " ".repeat(MAX_LSP_DOCUMENT_BYTES),
        )
        .unwrap();
    }
    assert!(
        lsp_workspace_sources_for_package(&workspace, Some(&package))
            .unwrap_err()
            .contains("33554432 source byte")
    );
    workspace.documents.remove("memory-0.oox");
    assert_eq!(
        lsp_workspace_sources_for_package(&workspace, Some(&package))
            .unwrap()
            .len(),
        16
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn inline_and_stored_sources_share_exact_utf8_byte_limits_and_preserve_old_state() {
    let mut workspace = LspWorkspace::default();
    let exact = "é".repeat(MAX_LSP_DOCUMENT_BYTES / 2);
    let request = serde_json::json!({"source": exact}).to_string();
    assert_eq!(
        request_source(&workspace, &request, "unused")
            .unwrap()
            .len(),
        MAX_LSP_DOCUMENT_BYTES
    );
    lsp_store_document(&mut workspace, "open.oox".into(), exact.clone()).unwrap();
    let oversized = format!("{exact}x");
    assert!(lsp_store_document(&mut workspace, "open.oox".into(), oversized.clone()).is_err());
    assert_eq!(workspace.documents["open.oox"], exact);
    for method in [
        "diagnostics",
        "formatting",
        "documentSymbols",
        "definition",
        "hover",
        "completion",
        "semanticTokens",
    ] {
        let request = serde_json::json!({"id":"bounded", "method":method, "path":"open.oox", "source":oversized}).to_string();
        let response: serde_json::Value =
            serde_json::from_str(&handle_lsp_request_with_workspace(&mut workspace, &request))
                .unwrap();
        assert_eq!(response["ok"], false, "{method}");
        assert!(response["error"]
            .as_str()
            .unwrap()
            .contains("2097152 byte editor limit"));
    }
    assert_eq!(request_source(&workspace, "{}", "open.oox").unwrap(), exact);
}

#[test]
fn disk_query_sources_require_bounded_regular_utf8_files_and_recover() {
    let root = env::temp_dir().join(format!(
        "oxide-editor-source-{}-{:032x}",
        process::id(),
        rand::random::<u128>()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join("source.oox");
    let workspace = LspWorkspace::default();
    let read = || request_source(&workspace, "{}", path.to_str().unwrap());
    let exact = "é".repeat(MAX_LSP_DOCUMENT_BYTES / 2);
    fs::write(&path, &exact).unwrap();
    assert_eq!(read().unwrap(), exact);
    fs::write(&path, format!("{exact}x")).unwrap();
    assert!(read().unwrap_err().contains("2097152 byte limit"));
    fs::write(&path, [0xff]).unwrap();
    assert!(read().is_err());
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(read().is_err());
    fs::remove_dir(&path).unwrap();
    fs::write(&path, "fn main() {}\n").unwrap();
    assert_eq!(read().unwrap(), "fn main() {}\n");
    #[cfg(unix)]
    {
        let alias = root.join("alias.oox");
        std::os::unix::fs::symlink(&path, &alias).unwrap();
        assert_eq!(
            request_source(&workspace, "{}", alias.to_str().unwrap()).unwrap(),
            "fn main() {}\n"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn incremental_edits_check_result_bytes_before_replacement_and_preserve_old_state() {
    let exact = format!("é{}", " ".repeat(MAX_LSP_DOCUMENT_BYTES - 2));
    assert_eq!(
        lsp_apply_range_change(&exact, 1, 1, 1, 2, "xy")
            .unwrap()
            .len(),
        MAX_LSP_DOCUMENT_BYTES
    );
    assert_eq!(
        lsp_apply_range_change(&exact, 1, 1, 1, 2, "")
            .unwrap()
            .len(),
        MAX_LSP_DOCUMENT_BYTES - 2
    );
    assert!(lsp_apply_range_change(&exact, 1, 1, 1, 1, "x").is_err());
    let mut workspace = LspWorkspace::default();
    lsp_store_document(&mut workspace, "open.oox".into(), exact.clone()).unwrap();
    let request = r#"{"id":"edit","method":"didChange","path":"open.oox","startLine":1,"startColumn":1,"endLine":1,"endColumn":1,"text":"x"}"#;
    let response: serde_json::Value =
        serde_json::from_str(&handle_lsp_request_with_workspace(&mut workspace, request)).unwrap();
    assert_eq!(response["ok"], false);
    assert_eq!(workspace.documents["open.oox"], exact);
}
