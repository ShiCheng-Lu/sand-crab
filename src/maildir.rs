use crate::smtp::MailTransaction;


pub async fn write_mail(mail: MailTransaction) {
    let write_path = format!("mail/{}/tmp/{}", mail.recipient, mail.id);
    tokio::fs::write(write_path.clone(), mail.data).await;

    // complete by renaming it
    let final_path = format!("mail/{}/new/{}", mail.recipient, mail.id);
    tokio::fs::rename(write_path, final_path).await;
}





