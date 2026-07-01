use std::error::Error;
use thirtyfour::prelude::*;

pub async fn dive_tool(
    driver_f: &WebDriver,
    url: &str,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    driver_f.goto(url).await?;

    let dump_script = r#"
        return JSON.stringify({ content: document.body.innerText });
    "#;

    let json: String = driver_f.execute(dump_script, vec![]).await?.convert()?;

    println!("{}", json);
    Ok(())
}
