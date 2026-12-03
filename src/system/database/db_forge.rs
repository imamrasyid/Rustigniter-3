//! Port of `system/database/DB_forge.php`.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiFieldDefinition {
    pub field_type: String,
    pub constraint: Option<u32>,
    pub null: bool,
    pub auto_increment: bool,
    pub default_value: Option<String>,
}

impl Default for CiFieldDefinition {
    fn default() -> Self {
        Self {
            field_type: "VARCHAR".into(),
            constraint: Some(255),
            null: false,
            auto_increment: false,
            default_value: None,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CiDbForge {
    fields: BTreeMap<String, CiFieldDefinition>,
    keys: Vec<String>,
    primary_keys: Vec<String>,
}

impl CiDbForge {
    pub fn add_field(&mut self, name: impl Into<String>, def: CiFieldDefinition) {
        self.fields.insert(name.into(), def);
    }

    pub fn add_key(&mut self, key: impl Into<String>, primary: bool) {
        let k = key.into();
        if primary {
            self.primary_keys.push(k);
        } else {
            self.keys.push(k);
        }
    }

    pub fn create_table_sql(&self, table: &str, if_not_exists: bool) -> String {
        let mut cols = Vec::new();
        for (name, def) in &self.fields {
            let mut col = match def.constraint {
                Some(c) => format!("{name} {}({c})", def.field_type),
                None => format!("{name} {}", def.field_type),
            };
            if !def.null {
                col.push_str(" NOT NULL");
            }
            if def.auto_increment {
                col.push_str(" AUTOINCREMENT");
            }
            if let Some(default) = &def.default_value {
                col.push_str(&format!(" DEFAULT '{default}'"));
            }
            cols.push(col);
        }
        if !self.primary_keys.is_empty() {
            cols.push(format!("PRIMARY KEY ({})", self.primary_keys.join(", ")));
        }
        let ine = if if_not_exists { "IF NOT EXISTS " } else { "" };
        format!("CREATE TABLE {ine}{table} ({});", cols.join(", "))
    }

    pub fn drop_table_sql(&self, table: &str, if_exists: bool) -> String {
        let ie = if if_exists { "IF EXISTS " } else { "" };
        format!("DROP TABLE {ie}{table};")
    }

    pub fn reset(&mut self) {
        self.fields.clear();
        self.keys.clear();
        self.primary_keys.clear();
    }
}
