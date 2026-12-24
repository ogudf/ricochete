# Ricochete

Puxe, solte e ricocheteie. Um jogo mobile de estilingue neon, feito em Rust compilado para WebAssembly.

**Jogar:** https://ogudf.github.io/ricochete/

- 15 ondas, chefes, 12 poderes combináveis e modo infinito
- Controle com um dedo, instalável na tela inicial e funciona offline

## Desenvolver
```sh
rustup target add wasm32-unknown-unknown
./build.sh                             # gera docs/
python3 -m http.server -d docs 8000
cargo run --release --example bot      # relatório de balanceamento
```
A simulação fica em `src/game.rs`; a interface, o som e o toque em `web/`.
