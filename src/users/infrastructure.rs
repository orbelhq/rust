use orbel::{Model, Storage, Table, Values};

use super::domain::User;

impl Model for User {
    const TABLE: &'static str = "users";
    const UNIQUE: &'static [&'static str] = &["email"];

    fn id_mut(&mut self) -> &mut i64 {
        &mut self.id
    }

    fn values(&self) -> Values {
        vec![("email", self.email.clone().into()), ("name", self.name.clone().into()), ("active", self.active.into())]
    }
}

/// The table of the users: `storage/data/users.json`, or the SQL table `users` with `STORAGE_DRIVER=database`.
pub(super) fn table(storage: &Storage) -> Table<User> {
    Table::new(storage)
}
