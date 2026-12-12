#[derive(Debug)]
pub struct UrlResult {
    pub url: String,
    pub status: Option<u16>,
    pub elapsed_ms: u128,
}
