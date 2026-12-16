use crate::{Next, Request, Response, Router};

struct ItemCatalog
{
    items: Vec<String>,
}

impl ItemCatalog
{
    fn sample() -> ItemCatalog
    {
        return ItemCatalog {
            items: vec![String::from("book"), String::from("pen")],
        };
    }
}

struct ItemsController;

#[router::controller]
impl ItemsController
{
    // Rails convention: `index` -> GET /items, returning `String` via IntoResponse.
    fn index(catalog: &ItemCatalog) -> String
    {
        return catalog.items.join(",");
    }

    // Rails convention: `show` -> GET /items/{id}, returning `Option<String>`.
    fn show(catalog: &ItemCatalog, id: usize) -> Option<String>
    {
        let item = catalog.items.get(id)?;
        return Some(item.clone());
    }

    // Explicit attribute with `&str` path param and `String` IntoResponse.
    #[post("{slug}")]
    fn add_slug(slug: &str) -> String
    {
        return format!("created {slug}");
    }

    // Leading `/` is an absolute route from the root, ignoring "/items".
    #[get("/health")]
    fn health() -> &'static str
    {
        return "ok";
    }
}

struct StatefulCounterController
{
    label: String,
}

#[router::controller("/counter")]
impl StatefulCounterController
{
    #[get]
    fn label(&self) -> Response
    {
        return router::ok(self.label.clone());
    }
}

mod auth
{
    use crate::{Next, Request, Response};

    pub fn require_auth(request: &Request, next: Next) -> Response
    {
        let Some(token) = request.header("Authorization")
        else
        {
            return router::unauthorized("missing token");
        };
        if token != "Bearer secret"
        {
            return router::unauthorized("invalid token");
        }
        return next(request);
    }
}

fn tag_global(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[global:{}]", response.body));
}

fn tag_controller_a(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[ctrl_a:{}]", response.body));
}

fn tag_controller_b(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[ctrl_b:{}]", response.body));
}

fn tag_action(request: &Request, next: Next) -> Response
{
    let response = next(request);
    return Response::new(response.status, format!("[action:{}]", response.body));
}

struct ProtectedController;

#[router::controller("/protected")]
#[middleware(auth::require_auth, tag_controller_a)]
#[middleware(tag_controller_b)]
impl ProtectedController
{
    #[get]
    fn list() -> &'static str
    {
        return "secret-list";
    }

    #[get("audited")]
    #[middleware(tag_action)]
    fn audited() -> &'static str
    {
        return "audited-data";
    }

    // Skips auth by short name while keeping `tag_controller_a` and `tag_controller_b`.
    #[get("semi-public")]
    #[skip_middleware(require_auth)]
    #[middleware(tag_action)]
    fn semi_public() -> &'static str
    {
        return "semi-public-data";
    }

    // Skips all controller-level middlewares; global middlewares still apply.
    #[get("public")]
    #[skip_middleware]
    fn public() -> &'static str
    {
        return "public-data";
    }
}

struct ActionOnlyMiddlewareController;

#[router::controller("/action-only")]
impl ActionOnlyMiddlewareController
{
    #[get("plain")]
    fn plain() -> &'static str
    {
        return "plain";
    }

    #[get("tagged")]
    #[middleware(tag_action)]
    fn tagged() -> &'static str
    {
        return "tagged";
    }
}

#[test]
fn supports_auto_prefix_di_rails_conventions_and_into_response()
{
    let server = Router::new()
        .add_service(ItemCatalog::sample())
        .add_controller::<ItemsController>();

    let list_response = server.handle(&Request::get("/items"));
    assert_eq!(list_response.status, 200);
    assert_eq!(list_response.body, "book,pen");

    let item_response = server.handle(&Request::get("/items/1"));
    assert_eq!(item_response.status, 200);
    assert_eq!(item_response.body, "pen");

    let missing_item = server.handle(&Request::get("/items/99"));
    assert_eq!(missing_item.status, 404);
    assert_eq!(missing_item.body, "not found");

    let health_response = server.handle(&Request::get("/health"));
    assert_eq!(health_response.status, 200);
    assert_eq!(health_response.body, "ok");
}

#[test]
fn matches_http_method_parses_params_and_reports_missing_service()
{
    let server = Router::new().add_controller::<ItemsController>();

    let post_response = server.handle(&Request::with_method("POST", "/items/notebook"));
    assert_eq!(post_response.status, 200);
    assert_eq!(post_response.body, "created notebook");

    let wrong_method = server.handle(&Request::with_method("DELETE", "/items/notebook"));
    assert_eq!(wrong_method.status, 404);

    let bad_id = server.handle(&Request::get("/items/not-a-number"));
    assert_eq!(bad_id.status, 500);
    assert_eq!(bad_id.body, "ItemCatalog is not registered");

    let server_with_service = server.add_service(ItemCatalog::sample());
    let invalid_param = server_with_service.handle(&Request::get("/items/not-a-number"));
    assert_eq!(invalid_param.status, 400);
    assert_eq!(invalid_param.body, "invalid parameter 'id'");
}

#[test]
fn supports_stateful_controller_instances()
{
    let server = Router::new().add_controller_instance(StatefulCounterController {
        label: String::from("primary"),
    });

    let response = server.handle(&Request::get("/counter"));
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "primary");
}

#[test]
fn controller_action_and_skip_middlewares_run_in_expected_order()
{
    let server = Router::new()
        .add_controller::<ProtectedController>()
        .layer(tag_global);

    // Without auth header, `auth::require_auth` short-circuits before controller/action tags.
    let denied = server.handle(&Request::get("/protected"));
    assert_eq!(denied.status, 401);
    assert_eq!(denied.body, "[global:missing token]");

    // With valid auth header, order is global -> ctrl_a -> ctrl_b -> action -> handler.
    let authorized_list =
        server.handle(&Request::get("/protected").with_header("authorization", "Bearer secret"));
    assert_eq!(authorized_list.status, 200);
    assert_eq!(
        authorized_list.body,
        "[global:[ctrl_a:[ctrl_b:secret-list]]]"
    );

    let audited = server
        .handle(&Request::get("/protected/audited").with_header("Authorization", "Bearer secret"));
    assert_eq!(audited.status, 200);
    assert_eq!(
        audited.body,
        "[global:[ctrl_a:[ctrl_b:[action:audited-data]]]]"
    );

    // Specific skip: `require_auth` removed, `ctrl_a`, `ctrl_b`, and `action` still run.
    let semi_public = server.handle(&Request::get("/protected/semi-public"));
    assert_eq!(semi_public.status, 200);
    assert_eq!(
        semi_public.body,
        "[global:[ctrl_a:[ctrl_b:[action:semi-public-data]]]]"
    );

    // Bare `#[skip_middleware]`: all controller middlewares skipped; global still runs.
    let public = server.handle(&Request::get("/protected/public"));
    assert_eq!(public.status, 200);
    assert_eq!(public.body, "[global:public-data]");
}

#[test]
fn action_only_middleware_applies_only_to_annotated_action()
{
    let server = Router::new().add_controller::<ActionOnlyMiddlewareController>();

    let plain = server.handle(&Request::get("/action-only/plain"));
    assert_eq!(plain.status, 200);
    assert_eq!(plain.body, "plain");

    let tagged = server.handle(&Request::get("/action-only/tagged"));
    assert_eq!(tagged.status, 200);
    assert_eq!(tagged.body, "[action:tagged]");
}
