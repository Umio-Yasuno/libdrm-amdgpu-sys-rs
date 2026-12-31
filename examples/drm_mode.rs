use libdrm_amdgpu_sys::{LibDrm, drmModePropType};
use std::fs::File;
use std::os::fd::AsRawFd;

fn main() {
    let f = File::open("/dev/dri/card0").unwrap();
    let fd = f.as_raw_fd();

    let libdrm = LibDrm::new().unwrap();
    libdrm.set_all_client_caps(fd);
    let drm_mode_res = libdrm.get_drm_mode_resources(fd).unwrap();
    let current_connectors = drm_mode_res.get_drm_mode_all_connector_current(fd);

    for connector in current_connectors.iter() {
        println!(
            "Connector {} ({}-{}), {}",
            connector.connector_id(),
            connector.connector_type(),
            connector.connector_type_id(),
            connector.connection(),
        );

        let modes = connector.get_modes();

        if !modes.is_empty() {
            println!("    Modes");
            for mode in connector.get_modes() {
                println!(
                    "        {}x{}@{:.2}{}{}",
                    mode.vdisplay,
                    mode.hdisplay,
                    mode.refresh_rate(),
                    if mode.type_is_preferred() {
                        " preferred"
                    } else {
                        ""
                    },
                    if mode.type_is_driver() { " driver" } else { "" },
                );
            }
        }

        if let Some(conn_prop) = connector.get_drm_mode_connector_properties(fd) {
            let mode_props = conn_prop.get_mode_property(fd);

            for (prop, value) in mode_props {
                let type_ = prop.property_type();

                println!(
                    "    {:?}, id: {}, value: {}, type: {}",
                    prop.name(),
                    prop.prop_id(),
                    value,
                    type_,
                );

                match type_ {
                    drmModePropType::RANGE => println!("        values: {:?}", prop.values()),
                    drmModePropType::ENUM => {
                        print!("        enums: [");
                        for enum_ in prop.enums().iter() {
                            print!("{:?}={}, ", enum_.name(), enum_.value);
                        }
                        println!("] ");
                    }
                    drmModePropType::BLOB => {
                        if let Some(b) = libdrm.get_drm_mode_property_blob(fd, value as u32) {
                            print!("        blob:");

                            for (i, byte) in b.data().iter().enumerate() {
                                if (i % 16) == 0 {
                                    print!("\n            ");
                                }
                                print!("{byte:02x}");
                            }

                            println!();
                        }
                    }
                    _ => {}
                }
            }
        }
        println!();
    }
}
