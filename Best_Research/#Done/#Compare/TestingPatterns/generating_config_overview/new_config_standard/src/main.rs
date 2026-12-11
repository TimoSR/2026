use new_config_standard::{
    config, email, email::EmailClient, http_server, http_server::HttpServer,
};

fn main() -> std::io::Result<()> {
    let _email_client = EmailClient::new(email::CONFIG);
    let _server = HttpServer::new(http_server::CONFIG);

    config::export()
}
