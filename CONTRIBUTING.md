# Contribuir a Lorkhan Codet

Gracias por tu interés en mejorar Lorkhan Codet. El proyecto está en beta y las contribuciones son bienvenidas.

## Antes de empezar

- Buscá issues existentes o abrí uno para discutir cambios grandes antes de implementarlos.
- Los cambios de comportamiento deben incluir pruebas cuando sea razonable.
- No incluyas secretos, tokens ni rutas personales en issues, capturas ni commits.

## Entorno de desarrollo

Requisitos:

- Rust 1.90 o posterior (edición 2024).
- Bibliotecas de desarrollo gráficas de tu sistema. En Debian/Ubuntu:

```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev \
  libxi-dev libxcursor-dev libxinerama-dev
```

Compilar y ejecutar:

```bash
cargo run -p codet
```

## Verificación obligatoria

Antes de abrir un pull request, ejecutá:

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo audit
```

## Estilo y arquitectura

- Seguí el formato de `cargo fmt` y evita advertir en clippy.
- Mantené la lógica de edición en `crates/core_editor` y el análisis de lenguajes en `crates/syntax` cuando sea posible, para que las pruebas no dependan de la interfaz.
- La interfaz usa egui/eframe en `crates/app`. Las pruebas de UI existentes son headless; agregá pruebas similares para cambios visuales o de edición.
- Las escrituras a archivos de usuario, configuración, sesión y recuperación deben usar `fs_utils::write_atomic` o `write_atomic_private`. No agregues `fs::write` directo para datos importantes.
- Los buffers del editor deben mantenerse consistentes con `TextBuffer`; usá `buffer.is_dirty()` y las operaciones de `core_editor` en vez de duplicar estado.

## Commits y pull requests

- Usá mensajes de commit claros, en español o inglés, que describan el cambio.
- Mantené los pull requests enfocados y explicá qué problema resuelven y cómo los probaste.
- Al modificar la interfaz, incluí capturas o una descripción breve del antes/después si es útil.
- No reescribas historial compartido ni hagas force-push sin coordinar con el mantenedor.

## Licencia

Al contribuir, aceptás que tu aporte se distribuirá bajo la licencia MIT del proyecto.
