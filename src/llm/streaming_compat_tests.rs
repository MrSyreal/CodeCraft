#[test]
fn normalizes_gemini_and_openai_compat_model_names() {
    let gemini_base = "https://generativelanguage.googleapis.com/v1beta/openai";
    assert_eq!(
        super::super::client::normalize_openai_compat_model(gemini_base, "models/gemini-2.5-flash"),
        "gemini-2.5-flash"
    );
    assert_eq!(
        super::super::client::normalize_openai_compat_model(gemini_base, "  gemini-2.5-flash  "),
        "gemini-2.5-flash"
    );
    assert_eq!(
        super::super::client::normalize_openai_compat_model("https://api.openai.com/v1", "gpt-4o"),
        "gpt-4o"
    );
}
