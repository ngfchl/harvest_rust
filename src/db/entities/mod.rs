pub mod my_site;
pub mod user;
pub mod downloader;
pub mod scheduled_task;
pub mod monkey_token;

pub use my_site::Entity as MySite;
pub use user::Entity as User;
pub use downloader::Entity as Downloader;
pub use scheduled_task::Entity as ScheduledTask;
pub use monkey_token::Entity as MonkeyToken;
