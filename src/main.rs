// Подключаем сгенерированный код (пакет demo из .proto)
pub mod demo {
    tonic::include_proto!("demo");
}

use demo::messenger_client::MessengerClient;
use demo::ChatMessage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Подключаемся к Lisp-серверу
    let mut client = MessengerClient::connect("http://127.0.0.1:50051").await?;

    println!("[RUST] Подключено к серверу. Отправка сообщения...");

    // Формируем запрос
    let request = tonic::Request::new(ChatMessage {
        sender_name: "Rust Process".into(),
        text: "Привет из мира Rust!".into(),
    });

    // Отправляем и получаем ответ
    let response = client.send_message(request).await?;
    let reply = response.into_inner();

    println!("[RUST] Ответ от сервера (success={}): {}", reply.success, reply.message);

    Ok(())
}