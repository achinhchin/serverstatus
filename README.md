# Downdetector LINE Bot

A lightweight, robust server monitoring tool written in Rust that sends push notifications to your LINE account when your server goes UP or DOWN. 

## Features
- Periodically checks an HTTP/HTTPS endpoint.
- Sends a LINE push message on state changes (UP -> DOWN, DOWN -> UP).
- Displays clear visual emojis (✅, 🔴, 📡).
- Automatically formats messages in Thai timezone (UTC+7).
- Configurable polling intervals for both "UP" and "DOWN" states to save resources.

## Prerequisites
1. **Rust:** You need to have Rust and Cargo installed to build the project.
2. **LINE Developer Account:**
   - Create a Provider and a Messaging API Channel at the [LINE Developers Console](https://developers.line.biz/console/).
   - Add the bot as a friend on your personal LINE account using the QR code in the "Messaging API" tab.

## Configuration

You must create two files in the root of this project before running it:

### 1. `secret`
Create a file named precisely `secret` (no extension) in the root directory. Paste your **Channel access token (long-lived)** here.
- You can get this from the "Messaging API" tab in your LINE Developers Console.
- Ensure there is no extra whitespace.

### 2. `settings.json`
Create a file named `settings.json` in the root directory with the following structure:
```json
{
    "link": "http://your-server.com",
    "UpInterval": 1,
    "DownInterval": 1,
    "LineUserID": "U1234567890abcdef1234567890abcdef"
}
```

- `link`: The full URL to monitor (must return an HTTP status code < 400 to be considered "UP").
- `UpInterval`: How often to check the server (in minutes) while the server is **UP**.
- `DownInterval`: How often to check the server (in minutes) while the server is **DOWN**.
- `LineUserID`: Your personal developer User ID. **This is NOT your LINE display ID.** You can find this in the **"Basic settings"** tab in the LINE Developers Console under "Your user ID". It must start with a `U`.

## Running the Monitor

Compile and run the project using Cargo:
```sh
# Run for development/testing
cargo run

# Build and run optimized release for production
cargo build --release
./target/release/downdetector
```

The monitor will print status updates to the terminal and push LINE notifications only when the status changes.
