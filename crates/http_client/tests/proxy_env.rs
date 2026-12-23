use gpui_http_client::{Url, read_proxy_from_env};

const PROXY_VARS: [&str; 6] = [
    "ALL_PROXY",
    "all_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
];

fn proxy_with_env(vars: &[(&str, &str)]) -> Option<Url> {
    for name in PROXY_VARS {
        // SAFETY: this binary has a single test, and nothing else in it reads or
        // writes the environment while the test runs.
        unsafe { std::env::remove_var(name) };
    }
    for (name, value) in vars {
        // SAFETY: as above.
        unsafe { std::env::set_var(name, value) };
    }
    read_proxy_from_env()
}

// The environment is shared by the whole process, so keep every case in one test.
#[test]
fn skips_proxy_variables_without_a_valid_url() {
    let proxy = Url::parse("http://proxy.example:8080").unwrap();

    assert_eq!(proxy_with_env(&[]), None);
    assert_eq!(proxy_with_env(&[("ALL_PROXY", "")]), None);
    assert_eq!(
        proxy_with_env(&[
            ("ALL_PROXY", proxy.as_str()),
            ("HTTPS_PROXY", "http://other.example"),
        ]),
        Some(proxy.clone())
    );
    for unusable in ["", "not a url"] {
        assert_eq!(
            proxy_with_env(&[("ALL_PROXY", unusable), ("HTTPS_PROXY", proxy.as_str())]),
            Some(proxy.clone()),
            "ALL_PROXY={unusable:?}"
        );
    }
}
