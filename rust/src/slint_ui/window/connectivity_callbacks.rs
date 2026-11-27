use super::super::*;

pub(super) fn register_connectivity_callbacks(
    window: &ListWindow,
    connectivity_requests: mpsc::Sender<crate::connectivity::Request>,
) {
    let connectivity_for_refresh = connectivity_requests.clone();
    let weak_for_connectivity_refresh = window.as_weak();
    window.on_refresh_connectivity(move || {
        if let Some(window) = weak_for_connectivity_refresh.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_refresh.send(crate::connectivity::Request::Refresh);
    });
    let connectivity_for_wifi = connectivity_requests.clone();
    let weak_for_wifi = window.as_weak();
    window.on_set_wifi_enabled(move |enabled| {
        if let Some(window) = weak_for_wifi.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_wifi.send(crate::connectivity::Request::SetWifi(enabled));
    });
    let connectivity_for_bluetooth = connectivity_requests.clone();
    let weak_for_bluetooth = window.as_weak();
    window.on_set_bluetooth_enabled(move |enabled| {
        if let Some(window) = weak_for_bluetooth.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ =
            connectivity_for_bluetooth.send(crate::connectivity::Request::SetBluetooth(enabled));
    });
    let connectivity_for_scan = connectivity_requests.clone();
    let weak_for_scan = window.as_weak();
    window.on_scan_bluetooth(move || {
        if let Some(window) = weak_for_scan.upgrade() {
            window.set_connectivity_busy(true);
            window.set_bluetooth_scanning(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_scan.send(crate::connectivity::Request::ScanBluetooth);
    });
    let connectivity_for_discoverable = connectivity_requests.clone();
    let weak_for_discoverable = window.as_weak();
    window.on_set_bluetooth_discoverable(move |enabled| {
        if let Some(window) = weak_for_discoverable.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_discoverable.send(
            crate::connectivity::Request::SetBluetoothDiscoverable(enabled),
        );
    });
    let connectivity_for_pairable = connectivity_requests.clone();
    let weak_for_pairable = window.as_weak();
    window.on_set_bluetooth_pairable(move |enabled| {
        if let Some(window) = weak_for_pairable.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_pairable
            .send(crate::connectivity::Request::SetBluetoothPairable(enabled));
    });
    let connectivity_for_device = connectivity_requests.clone();
    let weak_for_device = window.as_weak();
    window.on_bluetooth_device_action(move |address, action| {
        if let Some(window) = weak_for_device.upgrade() {
            window.set_connectivity_busy(true);
            window.set_connectivity_error("".into());
        }
        let _ = connectivity_for_device.send(crate::connectivity::Request::BluetoothDeviceAction {
            address: address.to_string(),
            action: action.to_string(),
        });
    });
    let weak_for_status_date = window.as_weak();
    window.on_refresh_status_date(move || {
        if let Some(window) = weak_for_status_date.upgrade() {
            update_system_clock(&window);
        }
    });
}
