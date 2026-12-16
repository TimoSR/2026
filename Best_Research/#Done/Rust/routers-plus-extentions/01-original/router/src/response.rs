pub struct Response
{
    pub status: u16,
    pub body: String,
}

impl Response
{
    pub fn new<Body>(status: u16, body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response {
            status,
            body: body.into(),
        };
    }

    pub fn ok<Body>(body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response::new(200, body);
    }

    pub fn bad_request<Body>(body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response::new(400, body);
    }

    pub fn unauthorized<Body>(body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response::new(401, body);
    }

    pub fn not_found<Body>(body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response::new(404, body);
    }

    pub fn internal_error<Body>(body: Body) -> Response
    where
        Body: Into<String>,
    {
        return Response::new(500, body);
    }
}

/// Builds a `200 OK` plain-text response.
pub fn ok<Body>(body: Body) -> Response
where
    Body: Into<String>,
{
    return Response::ok(body);
}

/// Builds a `400 Bad Request` plain-text response.
pub fn bad_request<Body>(body: Body) -> Response
where
    Body: Into<String>,
{
    return Response::bad_request(body);
}

/// Builds a `401 Unauthorized` plain-text response.
pub fn unauthorized<Body>(body: Body) -> Response
where
    Body: Into<String>,
{
    return Response::unauthorized(body);
}

/// Builds a `404 Not Found` plain-text response.
pub fn not_found<Body>(body: Body) -> Response
where
    Body: Into<String>,
{
    return Response::not_found(body);
}

/// Builds a `500 Internal Server Error` plain-text response.
pub fn internal_error<Body>(body: Body) -> Response
where
    Body: Into<String>,
{
    return Response::internal_error(body);
}

/// Converts a controller action's return value into a [`Response`].
pub trait IntoResponse
{
    fn into_response(self) -> Response;
}

impl IntoResponse for Response
{
    fn into_response(self) -> Response
    {
        return self;
    }
}

impl IntoResponse for String
{
    fn into_response(self) -> Response
    {
        return Response::ok(self);
    }
}

impl IntoResponse for &str
{
    fn into_response(self) -> Response
    {
        return Response::ok(self);
    }
}

impl<Value> IntoResponse for Option<Value>
where
    Value: IntoResponse,
{
    fn into_response(self) -> Response
    {
        match self
        {
            Some(value) => return value.into_response(),
            None => return Response::not_found("not found"),
        }
    }
}

impl<OkValue, ErrValue> IntoResponse for Result<OkValue, ErrValue>
where
    OkValue: IntoResponse,
    ErrValue: IntoResponse,
{
    fn into_response(self) -> Response
    {
        match self
        {
            Ok(value) => return value.into_response(),
            Err(error) => return error.into_response(),
        }
    }
}
