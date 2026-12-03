# Getting Started

## Installation

Add `codeigniter-rs` to your `Cargo.toml`:

```toml
[dependencies]
codeigniter-rs = "0.1.0"
actix-web = "4.11"
```

Or clone the repository and run the built-in server:

```sh
git clone https://github.com/imamrasyid/Rustigniter-3.git
cd Rustigniter-3
cargo run
```

The default server listens on `http://127.0.0.1:8080`.

## Project Structure

```text
src/
  application/
    config/         # CiAppConfig, CiDatabaseConfig, CiAutoloadConfig, CiRoutesConfig, CiMimes, etc.
    controllers/    # Application controllers (e.g. WelcomeController)
    views/          # Askama view structs
  system/
    core/           # CiApplication, RouterConfig, CiController, CiInput, CiOutput, CiLoader, CiHooks
    database/       # CiQueryBuilder, CiDbForge, CiDbResult, CiDbUtility, drivers (sqlite3, mysql, postgre, in_memory)
    helpers/        # 19 CI3 helpers (url, form, text, array, string, number, html, security, date, cookie, etc.)
    language/       # CiLanguage & English language packs
    libraries/      # Session, Cache, Form Validation, Encryption, Email, Upload, Migration, Profiler, etc.
templates/          # Askama HTML templates
tests/              # Integration & template tests
```

## Configuration

### Application Config (`CiAppConfig`)

`CiAppConfig` mirrors `application/config/config.php` with all 47 standard CI3 settings, and can parse legacy PHP config files:

```rust
use codeigniter_rs::application::config::config::CiAppConfig;

let cfg = CiAppConfig::from_php_source(r#"
    $config['base_url'] = 'https://example.com/';
    $config['index_page'] = '';
    $config['enable_hooks'] = TRUE;
    $config['sess_driver'] = 'files';
"#);
```

### Database Config (`CiDatabaseConfig`)

| Setting | Default | Environment Override |
| :--- | :--- | :--- |
| `dbdriver` | `"mysqli"` | `CI_DB_DRIVER` |
| `hostname` | `"localhost"` | `CI_DB_HOSTNAME` |
| `username` | `""` | `CI_DB_USERNAME` |
| `password` | `""` | `CI_DB_PASSWORD` |
| `database` | `""` | `CI_DB_DATABASE` |
| `dsn` | `""` | `CI_DB_DSN` |
| `dbprefix` | `""` | `CI_DB_PREFIX` |
| `db_debug` | `true` | `CI_DB_DEBUG` |
| `stricton` | `false` | `CI_DB_STRICTON` |
