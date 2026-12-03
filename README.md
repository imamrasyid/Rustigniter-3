# Rustigniter 3 (`codeigniter-rs`)

A faithful, Rust-native rebuild of the **CodeIgniter 3** MVC web framework powered by **Actix Web** and **Askama** templates.

## Features

- **Core Lifecycle**: `CiApplication`, `RouterConfig` (custom routes, wildcards, query-string triggers, dash translation, `404_override`), `CiHooks`, `CiSecurity`, `CiLanguage`.
- **MVC & Services**: `CiController`, `CiControllerContext`, `CiLoader`, `CiInput`, `CiOutput`, `CiModel`.
- **Database Layer**: `CiQueryBuilder`, `CiDbForge`, `CiDbResult`, `CiDbUtility` with built-in drivers for:
  - `SQLite3` (`rusqlite`) & `In-Memory`
  - `MySQL` / `MySQLi` (`mysql`)
  - `PostgreSQL` (`postgres`)
- **System Helpers & Libraries**: Full suite of CI3 helpers (`url`, `form`, `text`, `inflector`, `file`, `array`, `string`, `number`, `html`, `security`, `xml`, `directory`, `path`, `date`, `cookie`, `language`, `typography`, `smiley`, `captcha`) and libraries (`session`, `cache`, `form_validation`, `encryption`, `email`, `upload`, `pagination`, `parser`, `table`, `calendar`, `cart`, `migration`, `profiler`, `unit_test`, `user_agent`).
- **Templates**: Askama HTML templates under `templates/`.

## Quick Start

```sh
cargo run
```

The default server listens on `http://127.0.0.1:8080`.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## Documentation

See the full **[User Guide](docs/README.md)** for detailed documentation on:
- [Getting Started](docs/getting-started.md)
- [MVC, Routing & Lifecycle](docs/mvc-and-routing.md)
- [Database Reference](docs/database.md)
- [Libraries & Helpers Reference](docs/libraries-and-helpers.md)

## License

Licensed under the [MIT License](LICENSE).
