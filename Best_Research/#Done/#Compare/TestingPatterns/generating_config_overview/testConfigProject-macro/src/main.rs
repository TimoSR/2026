mod config_macro;
mod config_overview;
mod email;
mod http_server;

fn main() {
    match config_overview::write_overview_folder() {
        Ok(()) => println!("config overview written to {}/", config_overview::OVERVIEW_FOLDER_PATH),
        Err(error) => eprintln!("could not write config overview: {error}"),
    }

    http_server::start();
    email::send_welcome_email("someone@example.com");
}
