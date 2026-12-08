pub struct AppConfig {
    pub application_name: String,
    pub host: String,
    pub port: u16,
}

impl AppConfig {
   pub fn from_env() -> Self {
        Self {
            application_name: String::from("Fr API"),
            host: String::from("0, 0, 0, 0"),
            port: 8080,
        }
   }
}