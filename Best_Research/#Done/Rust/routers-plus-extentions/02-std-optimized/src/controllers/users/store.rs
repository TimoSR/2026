pub struct UserStore
{
    names: Vec<String>,
}

impl UserStore
{
    pub fn with_default_users() -> UserStore
    {
        return UserStore {
            names: vec![String::from("alice"), String::from("bob")],
        };
    }

    pub(crate) fn names(&self) -> &[String]
    {
        return &self.names;
    }

    pub(crate) fn get(&self, user_id: usize) -> Option<&str>
    {
        let name = self.names.get(user_id)?;
        return Some(name.as_str());
    }
}
