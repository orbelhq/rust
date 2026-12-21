use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use orbel::{Choice, Input, Page, Paging};

/// A user as it is stored. The API shows it as a `UserResponse`, its public contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct User {
    pub(crate) id: u64,
    pub(crate) email: String,
    pub(crate) name: String,
}

/// The query of a list: `?name=Ada&sort=-id`.
#[derive(Debug, Input)]
pub(crate) struct ListUsers {
    name: Option<String>,
    sort: Option<Sort>,
}

/// The order of a list: by id unless the client asks for another.
#[derive(Debug, Clone, Copy, Choice)]
enum Sort {
    Id,
    #[choice("-id")]
    NewestFirst,
    Name,
}

/// What it takes to create a user.
#[derive(Debug, Input)]
pub(crate) struct CreateUser {
    #[input(email, max = 254)]
    email: String,
    #[input(max = 80)]
    name: String,
}

/// The changes of a user: only the fields sent change.
#[derive(Debug, Input)]
pub(crate) struct UpdateUser {
    #[input(email, max = 254)]
    email: Option<String>,
    #[input(max = 80)]
    name: Option<String>,
}

/// Why a use case refuses to do what it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UserError {
    Missing(u64),
    EmailTaken,
}

/// The use cases of the users. Its clones share the same users, kept in the memory of the process: replace the store
/// by a database before you deploy.
#[derive(Debug, Clone, Default)]
pub(crate) struct Users(Arc<RwLock<Store>>);

#[derive(Debug, Default)]
struct Store {
    users: BTreeMap<u64, User>,
    last_id: u64,
}

impl ListUsers {
    fn selects(&self, user: &User) -> bool {
        self.name.as_ref().is_none_or(|name| *name == user.name)
    }
}

impl Users {
    /// A page of the users of that name, if any, in the order of the query.
    pub(crate) fn list(&self, query: &ListUsers, paging: Paging) -> Page<User> {
        let mut found = self.read().selected(query);
        query.sort.unwrap_or(Sort::Id).order(&mut found);

        Page::cut(found, paging)
    }

    pub(crate) fn find(&self, id: u64) -> Result<User, UserError> {
        self.read().users.get(&id).cloned().ok_or(UserError::Missing(id))
    }

    pub(crate) fn create(&self, input: CreateUser) -> Result<User, UserError> {
        let mut store = self.write();
        store.refuse_taken(&input.email, None)?;
        store.last_id += 1;
        let user = User { id: store.last_id, email: input.email, name: input.name };
        store.users.insert(user.id, user.clone());
        drop(store);

        Ok(user)
    }

    pub(crate) fn update(&self, id: u64, input: UpdateUser) -> Result<User, UserError> {
        let mut store = self.write();
        let current = store.users.get(&id).cloned().ok_or(UserError::Missing(id))?;
        let user = User { id, email: input.email.unwrap_or(current.email), name: input.name.unwrap_or(current.name) };
        store.refuse_taken(&user.email, Some(id))?;
        store.users.insert(id, user.clone());
        drop(store);

        Ok(user)
    }

    pub(crate) fn delete(&self, id: u64) -> Result<(), UserError> {
        self.write().users.remove(&id).map(drop).ok_or(UserError::Missing(id))
    }

    /// A panic cannot leave the store half changed: a poisoned lock is still right.
    fn read(&self) -> RwLockReadGuard<'_, Store> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, Store> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Store {
    fn selected(&self, query: &ListUsers) -> Vec<User> {
        self.users.values().filter(|user| query.selects(user)).cloned().collect()
    }

    /// Refuses an email that another user than `own` has.
    fn refuse_taken(&self, email: &str, own: Option<u64>) -> Result<(), UserError> {
        let taken = self.users.values().any(|user| Some(user.id) != own && user.email.eq_ignore_ascii_case(email));

        if taken { Err(UserError::EmailTaken) } else { Ok(()) }
    }
}

impl Sort {
    /// Orders users that are sorted by id.
    fn order(self, users: &mut [User]) {
        match self {
            Self::Id => {}
            Self::NewestFirst => users.reverse(),
            Self::Name => users.sort_by(by_name),
        }
    }
}

fn by_name(left: &User, right: &User) -> Ordering {
    left.name.cmp(&right.name)
}

impl fmt::Display for UserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(id) => write!(formatter, "User {id} does not exist."),
            Self::EmailTaken => formatter.write_str("The email is already taken."),
        }
    }
}
