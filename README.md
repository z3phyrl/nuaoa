# nuAOA

[Android Open Accessory Protocol 1.0](https://source.android.com/docs/core/interaction/accessories/aoa) that only depends on [nusb](https://docs.rs/nusb/latest/nusb/)

## Features
- only use nusb MaybeFuture
- yeah that's about it...

## Example
```rust
let mut watch = nusb::watch_devices()?;
let accessory_info = AccessoryInfo::builder()
    .manufacturer("z3phyrl")
    .model("nuaoa")
    .description("nuaoa example")
    .version("0.0.1")
    .uri("https://github.com/z3phyrl/nuaoa")
    .serial_number("1234567890")
    .build()?;
loop {
    match watch.next().await {
        Some(HotplugEvent::Connected(info)) => {
            let Ok(device) = info.open().await else {
                continue;
            };
            let Ok(interface) = device.claim_interface(0).await else {
                continue;
            };
            if info.accessory_mode().is_some() {
                let (r, w) = interface.get_io_endpoints(256)?;

                // Do something ...

            } else if let Ok(version) = interface
                .init_accessory_mode(accessory_info.clone(), Duration::from_secs(5))
                .await
            {
                println!("AOA v{version}");
            } else {
                panic!("Error")
            }
        }
        Some(HotplugEvent::Disconnected(id)) => {
            println!("{id:?} Disconnected")
        }
        None => {
            panic("Error")
        }
    }
}
```

## Note
all provided trait functions return MaybeFuture so you can use .wait() for synchronous calls but nusb::watch\_devices() does not use MaybeFuture so you'll need an async executor anyways.
