use reqwest::Client;
use reqwest::multipart;
use tokio::task::JoinHandle;

pub fn send_to_python_background(
    http_client: &Client,
    user_id: &str,
    target_id: &str,
    scan_type: &str,
    scan_label: &str,
    images: Vec<Vec<u8>>,
) -> JoinHandle<()> {
    let client = http_client.clone();
    let user = user_id.to_string();
    let target = target_id.to_string();
    let scan_kind = scan_type.to_string();
    let label = scan_label.to_string();

    tokio::spawn(async move {
        let mut form = multipart::Form::new()
            .text("user_id", user)
            .text("target_id", target.clone())
            .text("scan_type", scan_kind.clone());

        if images.len() == 1 {
            let filename = format!("{}_{}.png", target, label);
            let part = multipart::Part::bytes(images[0].clone()).file_name(filename);
            form = form.part("file", part);
        } else {
            for (i, img_bytes) in images.iter().enumerate() {
                let filename = format!("{}_{}_{}.png", target, label, i);
                let part = multipart::Part::bytes(img_bytes.clone()).file_name(filename);
                form = form.part(format!("files[{}]", i), part);
            }
        }

        println!(
            "Background task: Sending {} snapshot batch ({}) to Python server...",
            scan_kind, label
        );

        match client
            .post("http://127.0.0.1:8000/analyze")
            .multipart(form)
            .send()
            .await
        {
            Ok(response) => {
                if let Ok(res_text) = response.text().await {
                    println!("\nPython Server Analysis Result [{}]", label);
                    println!("{}", res_text);
                }
            }
            Err(err) => println!("Network error in background task [{}]: {:?}", label, err),
        }
    })
}
