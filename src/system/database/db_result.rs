//! Port of `system/database/DB_result.php`.

use super::db_query_builder::CiRow;

#[derive(Clone, Debug, Default)]
pub struct CiDbResult {
    rows: Vec<CiRow>,
}

impl CiDbResult {
    pub fn new(rows: Vec<CiRow>) -> Self {
        Self { rows }
    }

    pub fn result_array(&self) -> &[CiRow] {
        &self.rows
    }

    pub fn row_array(&self, index: usize) -> Option<&CiRow> {
        self.rows.get(index)
    }

    pub fn first_row(&self) -> Option<&CiRow> {
        self.rows.first()
    }

    pub fn last_row(&self) -> Option<&CiRow> {
        self.rows.last()
    }

    pub fn num_rows(&self) -> usize {
        self.rows.len()
    }
}
