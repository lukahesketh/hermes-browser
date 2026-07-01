use std::error::Error;

pub async fn search(
    query: String,
    location: String,
    max_pages: u32,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let client = reqwest::Client::builder().build()?;

    for page_num in 1..=max_pages {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "X-API-KEY",
            "142f26e08849f7419b8fca8a317ae6ab723becf1".parse()?,
        );
        headers.insert("Content-Type", "application/json".parse()?);

        let json = serde_json::json!({
            "q": query,
            "page": page_num,
            "gl": location,
            "hl": "en"
        });

        let response = client
            .request(reqwest::Method::POST, "https://google.serper.dev/search")
            .headers(headers)
            .json(&json)
            .send()
            .await?;

        let body = response.text().await?;

        println!("--- PAGE {} RESULTS ---\n{}", page_num, body);
    }

    Ok(())
}
