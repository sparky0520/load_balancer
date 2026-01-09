# Load Balancer in Rust

Balances load on three hardcoded servers using the Round Robin scheduling algorithm.

## Improvements

- Dynamically insert backend urls with a source of truth like .env
- Server instance build and start command script according to backend urls
