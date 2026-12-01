//! Exact literal HTTP(S) origin matching for explicitly mapped destinations.
use super::path;

pub(in crate::boundary) fn absolute_request(url: &str) -> Option<(&str, &str)> {
    let (_, suffix) = url.split_once("://")?;
    let end = url.len() - suffix.len() + suffix.find(['/', '?', '#']).unwrap_or(suffix.len());
    let (origin, resource) = url.split_at(end);
    if !valid_origin(origin) {
        return None;
    }
    Some((
        origin,
        path(if resource.starts_with('/') {
            resource
        } else {
            "/"
        })?,
    ))
}

pub(in crate::boundary) fn valid_origin(origin: &str) -> bool {
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "http" | "https") {
        return false;
    }
    let host = match authority.rsplit_once(':') {
        Some((host, port))
            if port.bytes().all(|byte| byte.is_ascii_digit())
                && port.parse::<u16>().is_ok_and(|port| port != 0) =>
        {
            host
        }
        Some(_) => return false,
        None => authority,
    };
    host.split('.').all(valid_host_label)
}

fn valid_host_label(label: &str) -> bool {
    !label.is_empty()
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}
