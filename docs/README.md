# Rustigniter 3 (`codeigniter-rs`) User Guide

Welcome to the official documentation for **Rustigniter 3** (`codeigniter-rs`), a faithful Rust-native port of CodeIgniter 3 powered by **Actix Web** and **Askama**.

## Table of Contents

1. **[Getting Started](getting-started.md)**
   - Installation & Running the Server
   - Project Structure
   - Configuration (`CiAppConfig`, `CiDatabaseConfig`, `CiAutoloadConfig`)
2. **[MVC, Routing & Lifecycle](mvc-and-routing.md)**
   - `CiApplication` Bootstrap & Dispatch
   - `RouterConfig` (Default Controller, Wildcards, Query-String Triggers, `404_override`)
   - `CiController` & `CiControllerContext`
   - `CiModel` & Askama Views (`templates/`)
   - `CiHooks`, `CiInput`, `CiOutput`
3. **[Database Reference](database.md)**
   - Supported Drivers (`SQLite3`, `MySQL`/`MySQLi`, `PostgreSQL`, `In-Memory`)
   - `CiQueryBuilder` (Select, Where, Join, Insert, Update, Delete)
   - Transactions (`begin`, `commit`, `rollback`)
   - `CiDbForge`, `CiDbResult`, `CiDbUtility`
4. **[Libraries & Helpers Reference](libraries-and-helpers.md)**
   - System Libraries (`CiSession`, `CiCache`, `CiValidation`, `CiEncryption`, `CiEmail`, `CiUpload`, etc.)
   - System Helpers (`url`, `form`, `text`, `array`, `string`, `number`, `html`, `security`, `date`, `cookie`, etc.)
   - Language Files (`CiLanguage` & `system/language/english/`)
