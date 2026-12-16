//! The Android toolkit: adb (`android_dev`), only while the person has turned on its switch,
//! off by default and forgotten on unpairing. adb here is the tests' stand-in program on the
//! test PATH.

mod common;

use agent_core::agent::{ANDROID_OFF, PAUSED};
use common::{call, fake, pair, Bench};
use serde_json::{json, Value};

#[tokio::test]
async fn the_android_toolkit_runs_adb_only_while_its_switch_is_on() {
    let (fake, bench) = (fake().await, Bench::new());
    let agent = bench.agent(&fake);
    pair(&agent, &fake).await;
    let devices = json!({"tool": "android_devices"});
    assert_eq!(call(&agent, &fake, "c1", "android_dev", devices.clone()).await, json!({"ok": false, "error": ANDROID_OFF}));
    agent.set_android_dev(true);
    assert!(agent.status().android_dev);
    // No adb on this PC: how to get it.
    let none = call(&agent, &fake, "c2", "android_dev", devices.clone()).await;
    assert_eq!(none["error"], agent_core::android::NO_ADB);
    // adb (the stand-in): the phones it lists.
    bench.script("adb", "out List of devices attached\nout R58M\tdevice model:Pixel_8");
    let listed = call(&agent, &fake, "c3", "android_dev", json!({"tool": "android_devices", "args": {}})).await;
    let phones: Value = serde_json::from_str(listed["result"]["text"].as_str().unwrap()).unwrap();
    assert_eq!(phones, json!([{"serial": "R58M", "state": "device", "model": "Pixel 8"}]));
    // Paused: refused, the switch on or not.
    agent.set_paused(true).await;
    assert_eq!(call(&agent, &fake, "p1", "android_dev", devices.clone()).await, json!({"ok": false, "error": PAUSED}));
    agent.set_paused(false).await;
    // An adb that cannot be started.
    let adb = bench.bin().join(format!("adb{}", common::EXE));
    std::fs::remove_file(&adb).unwrap();
    std::fs::write(&adb, "not a program").unwrap();
    let broken = call(&agent, &fake, "c4", "android_dev", devices).await;
    assert!(broken["error"].as_str().unwrap().starts_with("adb could not be run"), "{broken}");
    // Unpaired: forgotten.
    agent.unpair().await;
    assert!(!agent.state().android_dev);
}
