use crate::smtp::MailTransaction;


pub async fn write_mail(mail: MailTransaction) -> Result<(), Box<dyn std::error::Error>> {
    // create the maildir directories for this recipient
    tokio::fs::create_dir_all(format!("mail/{}/tmp", mail.recipient)).await?;
    tokio::fs::create_dir_all(format!("mail/{}/new", mail.recipient)).await?;
    tokio::fs::create_dir_all(format!("mail/{}/cur", mail.recipient)).await?;

    // maildir writes in 2 steps, first mail are written to tmp, then moved to new
    let write_path = format!("mail/{}/tmp/{}", mail.recipient, mail.id);
    tokio::fs::write(write_path.clone(), mail.data).await?;

    // complete by renaming it
    let final_path = format!("mail/{}/new/{}", mail.recipient, mail.id);
    tokio::fs::rename(write_path, final_path).await?;

    Ok(())
}
