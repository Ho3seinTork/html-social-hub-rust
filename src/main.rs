use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const HTML: &str = r#"<!DOCTYPE html>
<html lang="fa" dir="rtl">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>HTML Social Hub</title>
<style>
body { font-family: Tahoma, Arial, sans-serif; margin: 0; min-height: 100vh; display: grid; place-items: center; background: #0f172a; color: #e2e8f0; }
main { max-width: 640px; padding: 2rem; text-align: center; }
h1 { font-size: 2.5rem; margin-bottom: 1rem; }
p { line-height: 2; }
a { color: #38bdf8; }
</style>
</head>
<body>
<main>
<h1>HTML Social Hub</h1>
<p>این پروژه یک هاب اجتماعی ساده با رابط HTML است که با زبان Rust و فقط با کتابخانهٔ استاندارد آن ساخته شده است. این نسخهٔ ۰.۱.۰ نقطهٔ شروع پروژه است و صفحهٔ اصلی آن را روی رایانهٔ شما نمایش می‌دهد.</p>
<p><a href="https://ho3seintork.ir">ho3seintork.ir</a></p>
</main>
</body>
</html>
"#;

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0_u8; 4096];
    let _ = stream.read(&mut buffer);

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        HTML.len(),
        HTML
    );

    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn main() -> std::io::Result<()> {
    let address = "127.0.0.1:8080";
    let listener = TcpListener::bind(address)?;
    println!("HTML Social Hub is running at http://{address}");
    println!("Press Ctrl+C to stop.");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || handle_connection(stream));
            }
            Err(error) => eprintln!("Connection failed: {error}"),
        }
    }

    Ok(())
}
