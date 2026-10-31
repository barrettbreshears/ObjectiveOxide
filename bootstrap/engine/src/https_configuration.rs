pub fn parse_target(value: &str) -> Option<ureq::http::Uri> {
    if value.contains(['#', '\\'])
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return None;
    }
    let uri = value.parse::<ureq::http::Uri>().ok()?;
    if uri.scheme_str() != Some("https") {
        return None;
    }
    let authority = uri.authority()?;
    let host = authority.host();
    if host.is_empty()
        || authority.as_str().contains('@')
        || (authority.as_str() != host && !authority.port_u16().is_some_and(|port| port > 0))
    {
        return None;
    }
    Some(uri)
}

pub fn is_origin(value: &str) -> bool {
    parse_target(value).is_some_and(|uri| uri.path() == "/" && uri.query().is_none())
}

pub fn is_api_endpoint(value: &str) -> bool {
    parse_target(value)
        .is_some_and(|uri| uri.path() != "/" && !uri.path().is_empty() && uri.query().is_none())
}
