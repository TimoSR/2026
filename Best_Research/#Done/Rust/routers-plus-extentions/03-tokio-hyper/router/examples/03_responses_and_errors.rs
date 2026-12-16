// Example 3: Response helpers, `IntoResponse` return types (`Response`, `String`,
// `&str`, `Option`, `Result`), and built-in `.add_error_handling()`.
//
// Run with:
//     cargo run -p router --example 03_responses_and_errors

use router;

struct Catalog
{
    items: Vec<String>,
}

struct ResponsesController;

#[router::controller]
impl ResponsesController
{
    // `&'static str` -> 200 OK.
    #[get("str")]
    fn plain_str() -> &'static str
    {
        return "returned from &str";
    }

    // `String` -> 200 OK.
    #[get("string")]
    fn owned_string(catalog: &Catalog) -> String
    {
        return format!("items: {}", catalog.items.join(", "));
    }

    // `Option<T>` -> Some(v) becomes 200 OK, None becomes 404 Not Found.
    #[get("option/{id}")]
    fn optional_item(catalog: &Catalog, id: usize) -> Option<String>
    {
        let item = catalog.items.get(id)?;
        return Some(item.clone());
    }

    // `Result<OkValue, ErrValue>` -> returns either branch as a response.
    #[get("result/{id}")]
    fn result_item(catalog: &Catalog, id: usize) -> Result<String, router::Response>
    {
        let Some(item) = catalog.items.get(id)
        else
        {
            return Err(router::not_found(format!("item {id} does not exist")));
        };
        return Ok(format!("found {item}"));
    }

    // Explicit response status helpers.
    #[get("status/{code}")]
    fn explicit_status(code: u16) -> router::Response
    {
        match code
        {
            200 => return router::ok("everything is fine"),
            400 => return router::bad_request("bad input"),
            401 => return router::unauthorized("login required"),
            404 => return router::not_found("nothing here"),
            500 => return router::internal_error("something broke"),
            other => return router::Response::new(other, format!("custom status {other}")),
        }
    }

    // Panics inside actions are caught by `.add_error_handling()`.
    #[get("boom")]
    fn boom() -> router::Response
    {
        panic!("simulated unexpected failure");
    }
}

fn send(server: &router::Router, request: router::Request)
{
    let response = server.handle(&request);
    println!(
        "{} {} -> {} | {}",
        request.method, request.path, response.status, response.body
    );
}

fn main()
{
    let server = router::Router::new()
        .add_service(Catalog {
            items: vec![String::from("keyboard"), String::from("monitor")],
        })
        .add_controller::<ResponsesController>()
        .add_health_check()
        .add_error_handling();

    send(&server, router::Request::get("/health"));

    send(&server, router::Request::get("/responses/str"));
    send(&server, router::Request::get("/responses/string"));
    send(&server, router::Request::get("/responses/option/0"));
    send(&server, router::Request::get("/responses/option/9"));
    send(&server, router::Request::get("/responses/result/1"));
    send(&server, router::Request::get("/responses/result/9"));
    send(&server, router::Request::get("/responses/status/200"));
    send(&server, router::Request::get("/responses/status/400"));
    send(&server, router::Request::get("/responses/status/401"));
    send(&server, router::Request::get("/responses/status/404"));
    send(&server, router::Request::get("/responses/status/500"));
    send(&server, router::Request::get("/responses/boom"));
}
