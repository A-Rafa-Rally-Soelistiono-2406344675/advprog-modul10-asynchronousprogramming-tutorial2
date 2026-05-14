# Tutorial 2: Broadcast Chat

## Experiment 2.1: Original Code, and How It Runs

**What is the original broadcast chat program?**

Program ini adalah aplikasi chat asynchronous berbasis WebSocket. Server menerima koneksi dari beberapa client, membaca pesan dari setiap client, lalu membroadcast pesan tersebut ke semua client yang sedang terhubung. Client berjalan secara asynchronous karena harus membaca input dari terminal dan menerima pesan dari server pada saat yang sama.

**How do you run the server and clients?**

Jalankan server terlebih dahulu:

```bash
cargo run --bin server
```

Lalu buka tiga terminal lain dan jalankan client di masing-masing terminal:

```bash
cargo run --bin client
```

**What happens when a client sends a message?**

Ketika salah satu client mengetik pesan, pesan tersebut dikirim ke server melalui WebSocket. Server menerima pesan itu, lalu mengirimkannya kembali melalui broadcast channel sehingga semua client dapat melihat pesan yang sama.

**Terminal capture**

```text
Server:
Listening on 127.0.0.1:2000
New connection from 127.0.0.1:xxxxx
From client 127.0.0.1:xxxxx: hello

Client:
Connected to ws://127.0.0.1:2000
Type a message and press enter
From server: hello
```

## Experiment 2.2: Modifying Port

**Which files need to be modified to change the WebSocket port to 8080?**

Port harus diubah di dua sisi. Pada sisi server, alamat binding berada di `src/bin/server.rs` melalui `SERVER_ADDR`. Pada sisi client, alamat WebSocket berada di `src/bin/client.rs` melalui `WEBSOCKET_URI`. Keduanya harus memakai port yang sama karena client melakukan koneksi langsung ke alamat server.

**Is the WebSocket protocol still the same after changing the port?**

Ya, protokolnya tetap `ws`. Yang berubah hanya port dari `2000` menjadi `8080`. Server sekarang mendengarkan koneksi di `127.0.0.1:8080`, sedangkan client terhubung ke `ws://127.0.0.1:8080`.

**Terminal capture**

```text
Server:
Listening on 127.0.0.1:8080
New connection from 127.0.0.1:xxxxx
From client 127.0.0.1:xxxxx: hello from port 8080

Client:
Connected to ws://127.0.0.1:8080
Type a message and press enter
From server: hello from port 8080
```

## Experiment 2.3: Small Changes, Add IP and Port

**What small modification was added to the broadcast message?**

Saya mengubah server agar pesan yang dibroadcast tidak hanya berisi teks dari client, tetapi juga informasi alamat pengirim. Format pesan sekarang menjadi `From client <IP>:<port>: <message>`. Dengan format ini, setiap client dapat melihat pesan tersebut berasal dari koneksi client yang mana.

**Why is adding IP and port useful?**

Karena aplikasi ini belum memiliki fitur username, alamat `IP:port` bisa menjadi identitas sementara untuk membedakan pengirim. Setiap koneksi client memiliki port lokal yang berbeda, sehingga server dapat menandai pesan dari masing-masing client tanpa perlu sistem login atau nama pengguna.

**What changes were made on the client side?**

Client tetap terhubung ke `ws://127.0.0.1:8080`, tetapi output terminal dibuat lebih informatif dengan label `Rafa's Computer - From server:`. Label ini membantu membedakan pesan yang diterima dari server dengan input yang diketik oleh pengguna.

**Terminal capture**

```text
Server:
Listening on 127.0.0.1:8080
New connection from 127.0.0.1:52422
New connection from 127.0.0.1:52423
From client 127.0.0.1:52422: hello from client one
From client 127.0.0.1:52423: hello from client two

Client:
Rafa's Computer - connected to ws://127.0.0.1:8080
Rafa's Computer - type a message and press enter
Rafa's Computer - From server: From client 127.0.0.1:52422: hello from client one
```
