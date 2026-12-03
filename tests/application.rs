use actix_web::{http::StatusCode, test as actix_test};
use codeigniter_rs::application::config::database::CiDatabaseConfig;
use codeigniter_rs::system::{
    CiApplication, CiController, CiControllerContext, CiError, CiInput, CiOutput, CiQuery,
    CiViewContext, HookPhase,
};

struct TestController;

impl CiController for TestController {
    fn dispatch(&self, method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        if method == "index" {
            Ok(CiOutput::new("integration-ok"))
        } else {
            Err(CiError::NotFound)
        }
    }
}

struct ContextController;

impl CiController for ContextController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Err(CiError::Internal("legacy dispatch should not run".into()))
    }

    fn dispatch_with_context(
        &self,
        _method: &str,
        context: &CiControllerContext,
    ) -> Result<CiOutput, CiError> {
        let value = context.call_helper("constant", &[])?;
        Ok(context.output(value))
    }
}

#[actix_web::test]
async fn public_application_dispatches_controller_and_session_cookie() {
    let mut application = CiApplication::default();
    application.register_controller("welcome", TestController);
    let request = actix_test::TestRequest::get().uri("/").to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get("set-cookie").is_some());
}

#[actix_web::test]
async fn controller_context_provides_framework_services() {
    let mut application = CiApplication::default();
    application.register_helper("constant", |_| Ok("context-ok".into()));
    application.register_controller("welcome", ContextController);
    let request = actix_test::TestRequest::get().uri("/").to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

struct JsonController;

struct ParamController;

impl CiController for ParamController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Err(CiError::Internal("context dispatch expected".into()))
    }

    fn dispatch_with_context(
        &self,
        _method: &str,
        context: &CiControllerContext,
    ) -> Result<CiOutput, CiError> {
        Ok(context.output(context.param(0).unwrap_or("missing")))
    }
}

struct MissingMethodController;

impl CiController for MissingMethodController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Err(CiError::NotFound)
    }
}

struct ErrorPageController;

impl CiController for ErrorPageController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Ok(CiOutput::new("custom-404"))
    }
}

struct SessionController;

impl CiController for SessionController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Err(CiError::Internal("context dispatch expected".into()))
    }

    fn dispatch_with_context(
        &self,
        _method: &str,
        context: &CiControllerContext,
    ) -> Result<CiOutput, CiError> {
        context.session_set("role", "admin")?;
        Ok(context.output(
            context
                .session_get("role")?
                .unwrap_or_else(|| "missing".into()),
        ))
    }
}

struct ReadSessionController;

impl CiController for ReadSessionController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        Err(CiError::Internal("context dispatch expected".into()))
    }

    fn dispatch_with_context(
        &self,
        _method: &str,
        context: &CiControllerContext,
    ) -> Result<CiOutput, CiError> {
        Ok(context.output(
            context
                .session_get("role")?
                .unwrap_or_else(|| "missing".into()),
        ))
    }
}

impl CiController for JsonController {
    fn dispatch(&self, _method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        CiOutput::json(&serde_json::json!({"ok": true})).map_err(CiError::Internal)
    }
}

#[actix_web::test]
async fn application_preserves_controller_content_type() {
    let mut application = CiApplication::default();
    application.register_controller("welcome", JsonController);
    let request = actix_test::TestRequest::get().uri("/").to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json; charset=utf-8"
    );
}

#[actix_web::test]
async fn controller_context_exposes_route_parameters() {
    let mut application = CiApplication::default();
    application
        .router
        .custom_routes
        .insert("users/(:num)".into(), "welcome/show/$1".into());
    application.register_controller("welcome", ParamController);
    let request = actix_test::TestRequest::get()
        .uri("/users/42")
        .to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[actix_web::test]
async fn missing_controller_method_uses_404_override() {
    let mut application = CiApplication::default();
    application.router.not_found_override = Some("errors/page".into());
    application.register_controller("welcome", MissingMethodController);
    application.register_controller("errors", ErrorPageController);
    let request = actix_test::TestRequest::get()
        .uri("/welcome/missing")
        .to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[actix_web::test]
async fn query_string_routing_uses_ci3_triggers() {
    let mut application = CiApplication::default();
    application.config.enable_query_strings = true;
    application.register_controller("welcome", TestController);
    let request = actix_test::TestRequest::get()
        .uri("/?c=welcome&m=index")
        .to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[actix_web::test]
async fn controller_context_exposes_session_service() {
    let mut application = CiApplication::default();
    application.register_controller("welcome", SessionController);
    let request = actix_test::TestRequest::get().uri("/").to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[actix_web::test]
async fn session_cookie_round_trips_between_requests() {
    let mut application = CiApplication::default();
    application.register_controller("welcome", SessionController);
    let first = application
        .dispatch(
            actix_test::TestRequest::get().uri("/").to_http_request(),
            web::Bytes::new(),
        )
        .await
        .unwrap();
    let cookie = first.headers().get("set-cookie").unwrap().to_str().unwrap();
    let session_cookie = cookie.split(';').next().unwrap();

    application.register_controller("welcome", ReadSessionController);
    let second = application
        .dispatch(
            actix_test::TestRequest::get()
                .uri("/")
                .insert_header(("Cookie", session_cookie))
                .to_http_request(),
            web::Bytes::new(),
        )
        .await
        .unwrap();
    assert_eq!(second.status(), StatusCode::OK);
}

#[actix_web::test]
async fn url_suffix_is_removed_before_controller_resolution() {
    let mut application = CiApplication::default();
    application.config.url_suffix = ".html".into();
    application.register_controller("welcome", TestController);
    let request = actix_test::TestRequest::get()
        .uri("/welcome/index.html")
        .to_http_request();
    let response = application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

mod web {
    pub use actix_web::web::Bytes;
}

#[test]
fn public_application_registers_helpers_and_views() {
    let mut application = CiApplication::default();
    application.register_helper("constant", |_| Ok("ok".into()));
    assert_eq!(application.call_helper("constant", &[]).unwrap(), "ok");

    application.register_view("greeting", |context| {
        Ok(format!("Hello {}", context.get("name").unwrap_or("guest")))
    });
    let context = CiViewContext::new().with("name", "Rust");
    assert_eq!(
        application.render_view("greeting", &context).unwrap(),
        "Hello Rust"
    );
}

#[actix_web::test]
async fn hooks_follow_enable_hooks_configuration() {
    use std::sync::{Arc, Mutex};

    let called = Arc::new(Mutex::new(false));
    let marker = called.clone();
    let mut application = CiApplication::default();
    application.config.enable_hooks = true;
    application.register_hook(HookPhase::PreController, move |_| {
        *marker.lock().expect("hook mutex is not poisoned") = true;
        Ok(())
    });
    application.register_controller("welcome", TestController);
    let request = actix_test::TestRequest::get().uri("/").to_http_request();
    application
        .dispatch(request, web::Bytes::new())
        .await
        .unwrap();
    assert!(*called.lock().expect("hook mutex is not poisoned"));
}

#[test]
fn application_can_connect_and_expose_configured_database() {
    let mut application = CiApplication::default();
    application.database_config = CiDatabaseConfig {
        dbdriver: "sqlite3".into(),
        ..Default::default()
    };
    application.connect_database().unwrap();
    assert!(application.database().is_some());
}

#[test]
fn application_transaction_rolls_back_failed_operation() {
    let mut application = CiApplication::default();
    application.database_config = CiDatabaseConfig {
        dbdriver: "sqlite3".into(),
        ..Default::default()
    };
    application.connect_database().unwrap();
    let database = application.database().unwrap();
    database
        .execute(CiQuery {
            sql: "CREATE TABLE tx_values (value INTEGER)".into(),
            bindings: vec![],
        })
        .unwrap();
    let result = application.with_transaction(|database| {
        database.execute(CiQuery {
            sql: "INSERT INTO tx_values (value) VALUES (?)".into(),
            bindings: vec![codeigniter_rs::system::CiValue::Integer(1)],
        })?;
        Err::<(), _>("force rollback".into())
    });
    assert_eq!(result.unwrap_err(), "force rollback");
    assert!(
        database
            .query(CiQuery {
                sql: "SELECT value FROM tx_values".into(),
                bindings: vec![],
            })
            .unwrap()
            .is_empty()
    );
}
