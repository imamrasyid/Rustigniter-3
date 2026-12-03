use actix_web::{App, HttpRequest, HttpResponse, HttpServer, web};

use codeigniter_rs::application::controllers::WelcomeController;
use codeigniter_rs::system::{CiApplication, CiError};

async fn dispatch(
    request: HttpRequest,
    body: web::Bytes,
    app: web::Data<CiApplication>,
) -> Result<HttpResponse, CiError> {
    app.dispatch(request, body).await
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let mut application = CiApplication::default();
    application.register_controller("welcome", WelcomeController);
    let application = web::Data::new(application);

    HttpServer::new(move || {
        App::new()
            .app_data(application.clone())
            .default_service(web::route().to(dispatch))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
