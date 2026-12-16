use crate::{Response, Services};

pub(crate) fn check(_services: &Services, _params: &[&str]) -> Response
{
    return Response::ok("ok");
}
