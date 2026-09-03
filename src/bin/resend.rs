use std::env;

use resend_rs::types::CreateEmailBaseOptions;
use resend_rs::{Resend, Result};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let resend_api_key =
        env::var("TEST_RESEND_URL").expect("RESEND_API_KEY must be set");

    let resend = Resend::new(&resend_api_key);

    let from = "onboarding@resend.dev";
    let to = ["23newtonkamau@gmail.com"];
    let subject = "Test sending emails thru resend";

    let email = CreateEmailBaseOptions::new(from, to, subject)
        .with_html(
    r#"
    <!DOCTYPE html>
    <html>
    <head>
        <meta charset="UTF-8">
        <meta name="viewport" content="width=device-width, initial-scale=1.0">
    </head>

    <body style="
        margin: 0;
        padding: 0;
        font-family: Arial, Helvetica, sans-serif;
        background-color: #f4f4f5;
    ">
        <div style="
            max-width: 600px;
            margin: 40px auto;
            background-color: #ffffff;
            border-radius: 16px;
            overflow: hidden;
        ">

            <!-- Header -->
            <div style="
                padding: 32px;
                text-align: center;
                background-color: #111827;
                color: white;
            ">
                <h1 style="
                    margin: 0;
                    font-size: 28px;
                ">
                    🚀 WE DID IT!
                </h1>

                <p style="
                    margin-top: 10px;
                    margin-bottom: 0;
                    color: #d1d5db;
                ">
                    Your Rust backend is officially sending emails.
                </p>
            </div>

            <!-- Content -->
            <div style="
                padding: 40px 32px;
                color: #374151;
            ">
                <h2 style="
                    margin-top: 0;
                    color: #111827;
                    font-size: 24px;
                ">
                    Yo Newton! 👋
                </h2>

                <p style="
                    font-size: 16px;
                    line-height: 1.7;
                ">
                    Congratulations, bro. You just successfully sent an email
                    directly from your <strong>Rust backend</strong>.
                </p>

                <p style="
                    font-size: 16px;
                    line-height: 1.7;
                ">
                    This might look like a simple email, but it means your
                    backend can now communicate with the real world.
                </p>

                <div style="
                    margin: 30px 0;
                    padding: 20px;
                    background-color: #f9fafb;
                    border-radius: 12px;
                ">
                    <strong style="font-size: 18px;">
                        ⚡ Backend milestone unlocked
                    </strong>

                    <p style="
                        margin-bottom: 0;
                        line-height: 1.6;
                    ">
                        Authentication emails, password resets, payment
                        notifications, tenant alerts, and system notifications
                        are now within your reach.
                    </p>
                </div>

                <p style="
                    font-size: 16px;
                    line-height: 1.7;
                ">
                    Keep building. Keep breaking things. Keep fixing them.
                </p>

                <p style="
                    font-size: 18px;
                    font-weight: bold;
                    color: #111827;
                ">
                    This is just the beginning. 🚀
                </p>
            </div>

            <!-- Footer -->
            <div style="
                padding: 20px;
                text-align: center;
                font-size: 13px;
                color: #9ca3af;
                border-top: 1px solid #e5e7eb;
            ">
                Sent from your Rust + Axum backend 🦀
            </div>

        </div>
    </body>
    </html>
    "#,
);

    let response = resend.emails.send(email).await?;

    println!("{:?}", response);

    Ok(())
}