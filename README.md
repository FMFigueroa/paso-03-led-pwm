# Rust Embedded desde Cero

## paso-03-led-pwm

[![ESP32 CI](https://github.com/FMFigueroa/paso-03-led-pwm/actions/workflows/rust_ci.yml/badge.svg)](https://github.com/FMFigueroa/paso-03-led-pwm/actions/workflows/rust_ci.yml)

<p align="center">
  <img src="docs/rust-board.png" alt="ESP32-C3-DevKit-RUST-1" width="600">
</p>

Modulación del LED RGB on-board del DevKit vía el periférico RMT. El LED binario del paso-02 pasa a tener intensidad variable (gradiente de gris: R=G=B) con un ciclo de respiración simétrico. Hereda intacto el stack de WiFi + Provisioning + SecureStorage del paso 2.

> **Sobre el nombre:** el repo se llama `paso-03-led-pwm` por consistencia con el roadmap del curso, pero técnicamente no usa PWM clásico — usa el periférico RMT para alimentar un WS2812 (LED RGB direccionable). El resultado visual es equivalente, el protocolo por debajo es distinto. Cuando leas "PWM" en este repo, pensá "modulación de intensidad del LED".

## Qué hace este paso

1. **First boot (sin credenciales):** crea AP "Leonobitech-Setup" → usuario configura la red → reinicia
2. **Boots siguientes (provisionado):** lee credenciales de NVS → conecta a WiFi → LED on-board (GPIO2) respira con 8 niveles de brillo en loop infinito

## Pre-Requisitos

```bash
rustup --version          # Rust (nightly)
cmake --version           # Build system para ESP-IDF
ninja --version           # Backend de compilación
espflash --version        # Herramienta de flash
which ldproxy             # Linker proxy
```

Si falta algo:

```bash
# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Dependencias (macOS)
brew install cmake ninja python3

# Target RISC-V
rustup target add riscv32imc-unknown-none-elf

# Herramientas de flash y linkeo
cargo install espflash cargo-espflash ldproxy
```

### Hardware

**Cableado: ninguno.** El ESP32-C3-DevKit-RUST-1 tiene un WS2812 (LED RGB direccionable) integrado en la placa. El firmware lo maneja vía el periférico RMT. Sin protoboard, sin resistor, sin soldadura.

> **Sobre el GPIO del LED:** el código usa `GPIO2` porque es lo que funciona en la placa de desarrollo usada para este curso. Algunas variantes del **ESP32-C3-DevKit-RUST-1** tienen el WS2812 on-board en **GPIO8** — si al flashear no ves el LED respirando, cambiá `peripherals.pins.gpio2` por `peripherals.pins.gpio8` en `src/main.rs`. El pin exacto depende del revision de tu placa (chequeá el datasheet del board).

## Compilar y flashear

```bash
cargo espflash flash --release --monitor
```

El primer build descarga y compila el ESP-IDF SDK (~2GB). Los siguientes son incrementales.

## Ver el LED respirando

Una vez que el dispositivo está provisionado y conectado a WiFi, el monitor serial va a mostrar una línea por cada cambio de brillo:

```
I (12345) paso_03_led_pwm: Entering main loop — WS2812 breathing on GPIO2...
I (12845) paso_03_led_pwm: Brightness: 0%
I (13345) paso_03_led_pwm: Brightness: 25%
I (13845) paso_03_led_pwm: Brightness: 50%
I (14345) paso_03_led_pwm: Brightness: 75%
I (14845) paso_03_led_pwm: Brightness: 100%
I (15345) paso_03_led_pwm: Brightness: 75%
I (15845) paso_03_led_pwm: Brightness: 50%
I (16345) paso_03_led_pwm: Brightness: 25%
```

El LED on-board sube del 0 al 100 % de intensidad (en blanco, R=G=B) y baja al 25 % en 4 segundos, repitiendo el ciclo.

## Estructura

```
.cargo/config.toml         # Cross-compilation para riscv32imc-esp-espidf
Cargo.toml                 # Dependencias: + ws2812-esp32-rmt-driver + smart-leds-trait
rust-toolchain.toml        # Nightly + rust-src (build-std)
build.rs                   # Integración con ESP-IDF via embuild
sdkconfig.defaults         # WiFi, SoftAP, DHCP, NVS, mbedTLS, logging (igual paso-02)
src/
  main.rs                  # Punto de entrada: provisioning → WiFi → LED breathing
  led.rs                   # LedController — WS2812 vía RMT (NUEVO en paso 3)
  wifi.rs                  # Conexión WiFi Station (heredado intacto de paso-02)
  secure_storage.rs        # NVS wrapper con Zeroize (heredado intacto)
  provisioning.rs          # SoftAP + portal HTTP (heredado intacto)
```

## Dependencias

| Crate          | Uso                                                |
| -------------- | -------------------------------------------------- |
| `esp-idf-hal`  | Hardware Abstraction Layer (GPIO, RMT, modem)      |
| `esp-idf-svc`  | Servicios de alto nivel (WiFi, HTTP, NVS, logger)  |
| `embedded-svc` | Traits de servicios embedded (HTTP, ipv4)          |
| `heapless`     | Strings de tamaño fijo para config WiFi            |
| `zeroize`      | Borrado seguro de credenciales en memoria          |
| `log`          | Facade de logging (info!, error!, warn!)           |
| `anyhow`       | Manejo de errores con contexto                     |
| **`ws2812-esp32-rmt-driver`** | **Driver del WS2812 on-board vía RMT** |
| **`smart-leds-trait`**        | **Trait abstracto para drivers de LEDs (RGB8, SmartLedsWrite)** |

## Documentacion

Te invito a unirte a nuestro servidor de Discord para que no te pierdas el desarrollo completo del curso **Rust - Embedded desde Cero**. Encontraras documentacion detallada de cada paso, explicaciones profundas de conceptos, cuestionarios y soporte directo.

<a href="https://discord.gg/dYrqe9HZfz">
  <img alt="Discord" width="35px" src="https://img.icons8.com/external-justicon-lineal-color-justicon/64/external-discord-social-media-justicon-lineal-color-justicon.png"/>
</a>&ensp;
<a href="https://discord.gg/dYrqe9HZfz"><strong>Unirse al servidor — Curso Rust Embedded</strong></a>

## Roadmap

> Este repo es el **Paso 3** del curso **Rust Embedded desde Cero**.

- [Paso 1 — Scaffold del proyecto](https://github.com/FMFigueroa/paso-01-scaffold)
- [Paso 2 — WiFi Station](https://github.com/FMFigueroa/paso-02-wifi-station)
- **[Paso 3 — LED PWM](https://github.com/FMFigueroa/paso-03-led-pwm)** ← _este repo_
- [Paso 4 — WebSocket Client](https://github.com/FMFigueroa/paso-04-websocket)
- [Paso 5 — Light State Management](https://github.com/FMFigueroa/paso-05-light-state)
- [Paso 6 — Telemetria](https://github.com/FMFigueroa/paso-06-telemetry)
- [Paso 7 — Time Sync (SNTP)](https://github.com/FMFigueroa/paso-07-time-sync)
- [Paso 8 — Schedule & Auto Mode](https://github.com/FMFigueroa/paso-08-schedule)
- [Paso 9 — Concurrencia & Watchdog](https://github.com/FMFigueroa/paso-09-watchdog)


## Licencia

[MIT](LICENSE)
