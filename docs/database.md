# Database Reference

## Connecting to a Database

`codeigniter-rs` supports **SQLite3**, **In-Memory**, **MySQL/MySQLi**, and **PostgreSQL**:

```rust
use codeigniter_rs::system::connect_database;

// SQLite3 (in-memory or file path)
let sqlite = connect_database("sqlite3", ":memory:", "").unwrap();

// MySQL / MySQLi
let mysql = connect_database("mysqli", "my_database", "").unwrap();

// PostgreSQL
let pg = connect_database("postgre", "my_database", "").unwrap();
```

## Query Builder (`CiQueryBuilder`)

`CiQueryBuilder` produces parameterized `CiQuery { sql, bindings }` to prevent SQL injection:

```rust
use codeigniter_rs::system::database::db_query_builder::{CiQueryBuilder, CiValue};

let query = CiQueryBuilder::new()
    .select(&["id", "name", "email"])
    .from("users")
    .where_eq("active", CiValue::Boolean(true))
    .order_by("id", "DESC")
    .limit(10, Some(0))
    .build_select()
    .unwrap();
```

## Transactions

Every `CiDatabase` implementation supports `begin()`, `commit()`, and `rollback()`:

```rust
sqlite.begin().unwrap();
// execute queries...
sqlite.commit().unwrap();
```

## Schema Forge, Result & Utility

- **`CiDbForge`**: `add_field`, `add_key`, `create_table_sql`, `drop_table_sql`
- **`CiDbResult`**: `result_array`, `row_array`, `first_row`, `last_row`, `num_rows`
- **`CiDbUtility`**: `csv_from_result(&result, ",", "\n", "\"")`
