# MVC, Routing & Lifecycle

## Application Bootstrap (`CiApplication`)

`CiApplication` is the central runtime that coordinates routing, hooks, sessions, cache, language, database connections, and controller dispatch.

```rust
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
    let mut app = CiApplication::default();
    app.register_controller("welcome", WelcomeController);
    let data = web::Data::new(app);

    HttpServer::new(move || {
        App::new()
            .app_data(data.clone())
            .default_service(web::route().to(dispatch))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

## Routing (`RouterConfig`)

`RouterConfig` supports CodeIgniter 3 routing semantics:

| Feature | Description |
| :--- | :--- |
| `default_controller` | Fallback controller when URI is `/` (default: `"welcome"`) |
| Wildcards | `(:any)`, `(:num)`, `(:alpha)`, `(:alnum)` with `$1`, `$2` substitution |
| `translate_uri_dashes` | Translates `-` to `_` in controller and method segments |
| `404_override` | Custom controller/method invoked when no route matches |
| Query-string triggers | `?c=controller&m=method&d=directory` when enabled |

## Controllers (`CiController` & `CiControllerContext`)

```rust
use codeigniter_rs::system::{CiController, CiControllerContext, CiError, CiOutput};

pub struct HelloController;

impl CiController for HelloController {
    fn handle(&self, ctx: &mut CiControllerContext) -> Result<CiOutput, CiError> {
        let name = ctx.input().get("name").unwrap_or("World");
        Ok(CiOutput::new(format!("Hello, {name}!")))
    }
}
```

## Views (Askama Templates)

HTML views live in `templates/` (e.g. `templates/welcome_message.html`, `templates/error_page.html`) and are compiled at build time by Askama for type-safe, zero-overhead rendering.
