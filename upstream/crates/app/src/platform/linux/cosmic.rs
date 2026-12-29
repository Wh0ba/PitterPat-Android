#![allow(dead_code, non_camel_case_types, non_upper_case_globals, unused_imports, unused_variables)]
#![allow(clippy::all)]

use wayland_client::protocol::*;
use wayland_client::{self, backend as wayland_backend};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::*;

pub mod __interfaces {
    use wayland_client::backend as wayland_backend;
    use wayland_client::protocol::__interfaces::*;
    use wayland_protocols::ext::foreign_toplevel_list::v1::client::__interfaces::*;
    wayland_scanner::generate_interfaces!("src/platform/linux/cosmic-toplevel-info.xml");
}
use self::__interfaces::*;

wayland_scanner::generate_client_code!("src/platform/linux/cosmic-toplevel-info.xml");
