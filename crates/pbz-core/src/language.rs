//! One language setting drives both item names and the interface.

/// The game language that best fits `wanted` (a saved code or an OS locale such as `ko-KR`).
pub fn best<'a>(wanted: &str, available: &'a [String]) -> Option<&'a str> {
    let wanted = wanted.to_lowercase();
    let find = |code: &str| available.iter().find(|a| *a == code).map(String::as_str);
    let primary = wanted.split(['-', '_']).next().unwrap_or("");
    let regional = match primary {
        "zh" if ["tw", "hk", "mo", "hant"].iter().any(|r| wanted.contains(r)) => "zh-hant",
        "zh" => "zh-hans",
        "en" => "en-us",
        "pt" => "pt-br",
        "es" if wanted == "es" || wanted == "es-es" => "es-es",
        "es" => "es-419",
        _ => primary,
    };
    find(&wanted).or_else(|| find(regional)).or_else(|| find(primary)).or_else(|| find("en-us"))
        .or_else(|| available.first().map(String::as_str))
}

#[cfg(test)]
mod tests {
    #[test]
    fn follows_the_system_locale() {
        let have: Vec<String> = ["en-us", "es-419", "es-es", "ko", "pt-br", "zh-hans", "zh-hant"].map(String::from).into();
        for (wanted, got) in [("ko-KR", "ko"), ("ko", "ko"), ("en-GB", "en-us"), ("zh-TW", "zh-hant"), ("zh-CN", "zh-hans"),
            ("es-MX", "es-419"), ("es-ES", "es-es"), ("pt-PT", "pt-br"), ("sv-SE", "en-us"), ("", "en-us")] {
            assert_eq!(super::best(wanted, &have), Some(got), "{wanted}");
        }
        assert_eq!(super::best("ko", &[]), None);
    }
}
