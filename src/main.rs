// ─── Paso 3: LED — Modulación del WS2812 on-board vía RMT ───
//
// El ESP32 ya sabe conectarse a WiFi (paso 2). Ahora le enseñamos a
// modular el LED RGB on-board del DevKit con intensidad variable.
// Usamos el periférico RMT + el crate `ws2812-esp32-rmt-driver`, y
// simulamos "intensidad" con gradiente de gris (R=G=B).
//
// Módulos nuevos: led
// Módulos heredados intactos de paso-02: wifi, secure_storage, provisioning

// ─── Módulos ───

mod led;
mod provisioning;
mod secure_storage;
mod wifi;

// ─── Imports ───

use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

#[allow(unused_imports)]
use esp_idf_svc::sys as _;

use log::{error, info, warn};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use led::LedController;
use secure_storage::SecureStorage;

// ─── Configuración del ciclo de brillo ───
//
// Secuencia simétrica asc/desc: el LED "respira" subiendo del 0 al 100 %
// y volviendo al 0, sin saltos abruptos. Cada paso dura BREATH_STEP_MS.
const BRIGHTNESS_STEPS: &[u8] = &[0, 25, 50, 75, 100, 75, 50, 25];
const BREATH_STEP_MS: u32 = 500;

// ─── Punto de entrada ───
//
// Patrón main() → run() heredado de paso-02: main() no retorna Result,
// así que no puede usar ?. Delegamos toda la lógica a run() y si falla,
// logueamos + delay 10s + restart controlado.

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    info!("paso-03-led-pwm");

    if let Err(e) = run() {
        error!("Error fatal: {:?}", e);
        error!("Reiniciando en 10 segundos...");
        std::thread::sleep(Duration::from_secs(10));
        unsafe {
            esp_idf_svc::sys::esp_restart();
        }
    }
}

fn run() -> anyhow::Result<()> {
    // ─── Inicialización del sistema ───

    let peripherals = Peripherals::take()?;
    let sysloop = EspSystemEventLoop::take()?;

    // NVS partition — necesaria para SecureStorage (credenciales en flash)
    let nvs_partition = EspDefaultNvsPartition::take()?;

    // ─── LED con RMT / WS2812 ───
    //
    // Dos recursos se mueven al LedController:
    //   • rmt.channel0 — canal del periférico RMT que genera los pulsos
    //   • pins.gpio2  — pin físico del WS2812 on-board (ver README por variantes de GPIO)
    //
    // El driver `Ws2812Esp32Rmt` usa estos dos recursos internamente para
    // emitir la trama de 24 bits (G,R,B) cada vez que llamamos set_brightness.

    let led_controller = LedController::new(peripherals.rmt.channel0, peripherals.pins.gpio2)?;

    // Arc<Mutex<LedController>> — mismo patrón que SecureStorage en paso-02,
    // ahora aplicado a un periférico. Es redundante en paso-03 (el único
    // thread que escribe es este), pero deja el LED listo para paso-04
    // cuando el thread WebSocket necesite cambiar el brillo remotamente.
    let led = Arc::new(Mutex::new(led_controller));

    info!("LED WS2812 configurado en GPIO2 (RMT channel 0)");

    // ─── Secure Storage ───
    //
    // Arc<Mutex<T>> permite compartir SecureStorage entre main y el
    // handler HTTP del provisioning (que corre en otro thread).
    // Arc = Atomic Reference Counted (shared ownership entre threads)
    // Mutex = exclusión mutua (solo un thread accede a la vez)
    let storage = SecureStorage::new(nvs_partition.clone())?;
    let storage = Arc::new(Mutex::new(storage));

    // ─── Check: ¿Está provisionado? ───

    let is_provisioned = {
        let storage = storage.lock().unwrap();
        storage.is_provisioned()?
    };

    if !is_provisioned {
        // ─── Modo Provisioning ───

        warn!("Device not provisioned!");
        info!("Starting provisioning mode...");
        info!("Connect to WiFi: 'Leonobitech-Setup' / Password: 'setup1234'");
        info!("Then open http://192.168.4.1 in your browser");

        // start_provisioning() NUNCA retorna — reinicia el chip al completar
        provisioning::start_provisioning(peripherals.modem, sysloop, storage)?;

        return Ok(());
    }

    // ─── Modo Normal: Conectar a WiFi ───

    info!("Device is provisioned, loading credentials...");

    let credentials = {
        let storage = storage.lock().unwrap();
        storage.load_credentials()?
    };

    info!("Device ID: {}", credentials.device_id);
    info!("Connecting to WiFi: {}", credentials.wifi_ssid);

    // wifi::connect() retorna Box<EspWifi> — debe mantenerse vivo.
    // Si _wifi se dropea, la conexión WiFi se pierde (RAII).
    let _wifi = wifi::connect(
        &credentials.wifi_ssid,
        &credentials.wifi_password,
        peripherals.modem,
        sysloop,
    )?;

    info!("WiFi connected!");

    // drop() explícito para zeroizar credenciales de memoria.
    // ZeroizeOnDrop sobreescribe los Strings con ceros antes de liberar.
    drop(credentials);
    info!("Credentials zeroized from memory");

    // ─── Loop principal: respiración del LED ───
    //
    // Iteramos sobre BRIGHTNESS_STEPS — una secuencia simétrica que sube
    // del 0 al 100 y vuelve al 0. Cada paso dura BREATH_STEP_MS milisegundos.
    //
    // El lock se adquiere, se usa y se libera DENTRO del bloque for —
    // aunque en paso-03 nadie más compite por el LED, mantenemos la
    // disciplina de lock-en-bloque que vamos a necesitar en paso-04.

    info!("Entering main loop — WS2812 breathing on GPIO2...");
    loop {
        for &step in BRIGHTNESS_STEPS {
            {
                let mut led = led.lock().unwrap();
                led.set_brightness(step)?;
            }
            info!("Brightness: {}%", step);
            FreeRtos::delay_ms(BREATH_STEP_MS);
        }
    }
}
