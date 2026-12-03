use askama::Template;
use codeigniter_rs::application::views::WelcomeMessage;

#[test]
fn welcome_template_preserves_original_ci3_title_and_dynamic_footer() {
    let page = WelcomeMessage {
        environment: "development",
        version: "3.1.13-rs",
        elapsed_seconds: 0.123456,
    };
    let body = page.render().unwrap();
    assert!(body.contains("<title>Welcome to CodeIgniter!</title>"));
    assert!(body.contains("CodeIgniter Version <strong>3.1.13-rs</strong>"));
}
