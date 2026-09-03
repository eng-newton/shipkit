use axum::{
    extract::Multipart,
    Json,
};
use reqwest::Client;
use serde_json::json;

pub async fn upload_image(
    mut multipart: Multipart,
) -> Json<serde_json::Value> {
    while let Some(field) = multipart.next_field().await.unwrap() {
        let file_name = field.file_name().unwrap_or("image.jpg").to_string();
        let file_bytes = field.bytes().await.unwrap();

        // Generate your unique filename
        let key = format!("uploads/{}", uuid::Uuid::new_v4());

        // Upload bytes to Cloudflare R2
        // Example using an S3-compatible client would happen here

        let image_url = format!(
            "https://images.yourdomain.com/{}",
            key
        );

        return Json(json!({
            "message": "Image uploaded successfully",
            "file_name": file_name,
            "url": image_url
        }));
    }

    Json(json!({
        "error": "No image provided"
    }))
}