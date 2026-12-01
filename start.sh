cargo build --release
sudo setcap 'cap_net_bind_service=+ep' ./target/release/sand-crab
./target/release/sand-crab
