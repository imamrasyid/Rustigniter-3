use crate::system::database::{CiDatabase, CiQueryBuilder, CiRow, CiValue};

pub trait CiModel: Send + Sync {
    fn table(&self) -> &str;
    fn primary_key(&self) -> &str {
        "id"
    }

    fn find(&self, database: &dyn CiDatabase, id: CiValue) -> Result<Option<Vec<CiValue>>, String> {
        let query = CiQueryBuilder::select(["*"])
            .from(self.table())
            .where_eq(self.primary_key(), id)
            .limit(1)
            .build()?;
        Ok(database.query(query)?.into_iter().next())
    }

    fn find_row(&self, database: &dyn CiDatabase, id: CiValue) -> Result<Option<CiRow>, String> {
        let query = CiQueryBuilder::select(["*"])
            .from(self.table())
            .where_eq(self.primary_key(), id)
            .limit(1)
            .build()?;
        Ok(database.query_rows(query)?.into_iter().next())
    }

    fn all(&self, database: &dyn CiDatabase) -> Result<Vec<CiRow>, String> {
        database.query_rows(CiQueryBuilder::select(["*"]).from(self.table()).build()?)
    }

    fn insert(
        &self,
        database: &dyn CiDatabase,
        fields: &[(String, CiValue)],
    ) -> Result<u64, String> {
        if fields.is_empty() {
            return Err("Model insert requires at least one field".into());
        }
        database.execute(CiQueryBuilder::insert(self.table(), fields)?)
    }

    fn update(
        &self,
        database: &dyn CiDatabase,
        id: CiValue,
        fields: &[(String, CiValue)],
    ) -> Result<u64, String> {
        if fields.is_empty() {
            return Err("Model update requires at least one field".into());
        }
        database.execute(CiQueryBuilder::update(
            self.table(),
            fields,
            self.primary_key(),
            id,
        )?)
    }

    fn delete(&self, database: &dyn CiDatabase, id: CiValue) -> Result<u64, String> {
        database.execute(CiQueryBuilder::delete(self.table(), self.primary_key(), id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::database::CiQuery;
    struct UsersModel;

    impl CiModel for UsersModel {
        fn table(&self) -> &str {
            "users"
        }
    }

    struct FakeDatabase {}

    impl CiDatabase for FakeDatabase {
        fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String> {
            assert_eq!(query.sql, "SELECT * FROM users WHERE id = ? LIMIT 1");
            Ok(vec![vec![CiValue::Integer(7)]])
        }

        fn execute(&self, query: CiQuery) -> Result<u64, String> {
            assert!(
                query.sql == "DELETE FROM users WHERE id = ?"
                    || query.sql.starts_with("INSERT INTO users")
                    || query.sql.starts_with("UPDATE users")
            );
            Ok(1)
        }

        fn query_rows(&self, query: CiQuery) -> Result<Vec<CiRow>, String> {
            assert_eq!(query.sql, "SELECT * FROM users WHERE id = ? LIMIT 1");
            Ok(vec![("id".into(), CiValue::Integer(7))]
                .into_iter()
                .collect::<CiRow>()
                .into_iter()
                .map(|(key, value)| [(key, value)].into_iter().collect())
                .collect())
        }
    }

    #[test]
    fn finds_a_row_through_the_model_contract() {
        let model = UsersModel;
        let database = FakeDatabase {};
        assert_eq!(
            model.find(&database, CiValue::Integer(7)).unwrap(),
            Some(vec![CiValue::Integer(7)])
        );
    }

    #[test]
    fn deletes_through_the_model_contract() {
        let model = UsersModel;
        let database = FakeDatabase {};
        assert_eq!(model.delete(&database, CiValue::Integer(7)).unwrap(), 1);
    }

    #[test]
    fn finds_named_row_through_the_model_contract() {
        let model = UsersModel;
        let database = FakeDatabase {};
        assert_eq!(
            model
                .find_row(&database, CiValue::Integer(7))
                .unwrap()
                .unwrap()
                .get("id"),
            Some(&CiValue::Integer(7))
        );
    }

    #[test]
    fn writes_through_insert_and_update_contracts() {
        let model = UsersModel;
        let database = FakeDatabase {};
        let fields = vec![("name".into(), CiValue::Text("Rust".into()))];
        assert_eq!(model.insert(&database, &fields).unwrap(), 1);
        assert_eq!(
            model
                .update(&database, CiValue::Integer(7), &fields)
                .unwrap(),
            1
        );
    }
}
