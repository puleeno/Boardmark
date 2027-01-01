mod crypto;
mod models;
mod platform;
mod slint_app;
mod storage;
mod trello_import;

fn main() -> Result<(), slint::PlatformError> {
    slint_app::run()
}
