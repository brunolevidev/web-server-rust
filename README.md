# Web Server in Rust

This is a simple web server implemented in Rust. It listens for incoming HTTP requests and serves static files from the `static` directory. The server uses a thread pool to handle multiple connections concurrently.

## Usage

1. Clone the repository:
   ```bash
   git clone
    ```
2. Navigate to the project directory:
   ```bash
   cd web-server-rust
   ```
3. Build and run the server:
   ```bash
   cargo run
   ```

4. Open a web browser and navigate to `http://127.0.0.1:8080`. You should see the contents of the `static` directory. Click on any file to view it.
