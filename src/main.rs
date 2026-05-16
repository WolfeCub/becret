use secure_types::SecureString;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let master_pass = SecureString::from(rpassword::prompt_password("Master password: ")?);

    let url = "https://bw.joshwolfe.ca";
    let settings = bitwarden::ClientSettings {
        identity_url: format!("{}/identity", url),
        api_url: format!("{}/api", url),
        user_agent: "becret".to_string(),
        device_type: bitwarden::DeviceType::SDK,
        ..Default::default()
    };

    let mut client = bitwarden::Client::new(Some(settings));

    let request = bitwarden::auth::login::PasswordLoginRequest {
        email: "user@example.com".to_string(),
        password: "your-master-password".to_string(),
        two_factor: None,
    };

    let response = client.auth().login_password(&request).await?;

    Ok(())
}
