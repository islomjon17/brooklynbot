#!/usr/bin/env bash
set -euo pipefail

APP_DIR="${APP_DIR:-/opt/telegram-invite-bot}"
SERVICE_NAME="${SERVICE_NAME:-bot.service}"
BIN_NAME="telegram-invite-bot"

if [[ ! -f .env ]]; then
  echo "Missing .env in the project root. Copy .env.example to .env and fill in secrets."
  exit 1
fi

echo "Building release binary..."
cargo build --release --locked

echo "Installing to ${APP_DIR}..."
sudo mkdir -p "${APP_DIR}"
sudo cp "target/release/${BIN_NAME}" "${APP_DIR}/${BIN_NAME}"
sudo cp .env "${APP_DIR}/.env"
sudo cp deploy/bot.service "/etc/systemd/system/${SERVICE_NAME}"

if ! id -u botuser >/dev/null 2>&1; then
  sudo useradd --system --create-home --shell /usr/sbin/nologin botuser
fi

sudo chown -R botuser:botuser "${APP_DIR}"
sudo chmod 750 "${APP_DIR}"
sudo chmod 600 "${APP_DIR}/.env"
sudo chmod 755 "${APP_DIR}/${BIN_NAME}"

sudo systemctl daemon-reload
sudo systemctl enable --now "${SERVICE_NAME}"
sudo systemctl --no-pager --full status "${SERVICE_NAME}"
