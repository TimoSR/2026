use router;

use crate::controllers::users::store::UserStore;

pub struct UsersController;

#[router::controller]
impl UsersController
{
    #[get]
    fn list(store: &UserStore) -> String
    {
        let mut body = String::new();
        let mut user_id: usize = 0;
        for user_name in store.names()
        {
            body.push_str(&format!("{user_id}: {user_name}\n"));
            user_id += 1;
        }
        return body;
    }

    #[get("{id}")]
    fn get(store: &UserStore, id: usize) -> router::Response
    {
        let Some(user_name) = store.get(id)
        else
        {
            return router::not_found("no such user");
        };
        return router::ok(format!("user {user_name}"));
    }

    // Leading `/` makes this an absolute route from the root, ignoring "/users".
    #[get("/boom")]
    fn boom() -> router::Response
    {
        panic!("db connection lost");
    }
}
