.PHONY: fmt clippy test build run docker docker-up docker-down deploy fly-deploy

fmt:
	cargo fmt --all

clippy:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --locked

build:
	cargo build --release --locked

run:
	cargo run --release --locked

docker:
	docker build -t telegram-invite-bot:latest .

docker-up:
	docker compose up -d --build

docker-down:
	docker compose down

deploy:
	bash deploy/deploy.sh

fly-deploy:
	fly deploy
