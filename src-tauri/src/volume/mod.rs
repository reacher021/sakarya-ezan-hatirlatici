use crate::logging;

#[derive(Debug, Clone)]
pub struct VolumeSnapshot {
    pub previous_scalar: f32,
    pub restore_at_unix: i64,
}

#[derive(Debug, Default)]
pub struct VolumeController {
    active: Option<VolumeSnapshot>,
}

impl VolumeController {
    pub fn lower_for_prayer(
        &mut self,
        target_percent: u32,
        restore_at_unix: i64,
    ) -> Result<(), String> {
        let previous = get_master_volume()?;
        let target = (target_percent as f32 / 100.0).clamp(0.0, 1.0);
        set_master_volume(target)?;
        self.active = Some(VolumeSnapshot {
            previous_scalar: previous,
            restore_at_unix,
        });
        logging::info(&format!(
            "Sistem sesi %{:.0} seviyesinden %{target_percent} seviyesine düşürüldü.",
            previous * 100.0
        ));
        Ok(())
    }

    pub fn tick_restore(&mut self, now_unix: i64) {
        let Some(active) = self.active.clone() else {
            return;
        };
        if now_unix < active.restore_at_unix {
            return;
        }
        match set_master_volume(active.previous_scalar) {
            Ok(()) => {
                logging::info(&format!(
                    "Sistem sesi önceki seviyeye (%{:.0}) geri yüklendi.",
                    active.previous_scalar * 100.0
                ));
            }
            Err(err) => {
                logging::warn(&format!("Ses geri yüklenemedi: {err}"));
            }
        }
        self.active = None;
    }

    pub fn clear(&mut self) {
        self.active = None;
    }
}

#[cfg(windows)]
fn get_master_volume() -> Result<f32, String> {
    windows_volume::get_master_volume()
}

#[cfg(windows)]
fn set_master_volume(scalar: f32) -> Result<(), String> {
    windows_volume::set_master_volume(scalar)
}

#[cfg(not(windows))]
fn get_master_volume() -> Result<f32, String> {
    Err("Ses kontrolü yalnızca Windows'ta desteklenir.".to_string())
}

#[cfg(not(windows))]
fn set_master_volume(_scalar: f32) -> Result<(), String> {
    Err("Ses kontrolü yalnızca Windows'ta desteklenir.".to_string())
}

#[cfg(windows)]
mod windows_volume {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };

    struct ComGuard {
        should_uninit: bool,
    }

    impl ComGuard {
        fn new() -> Result<Self, String> {
            let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            if hr.is_ok() {
                Ok(Self {
                    should_uninit: true,
                })
            } else if hr == windows::core::HRESULT(0x80010106u32 as i32) {
                // RPC_E_CHANGED_MODE — COM already initialized differently; continue.
                Ok(Self {
                    should_uninit: false,
                })
            } else {
                Err(format!("COM başlatılamadı: {hr:?}"))
            }
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe { CoUninitialize() };
            }
        }
    }

    fn endpoint_volume() -> Result<(ComGuard, IAudioEndpointVolume), String> {
        let guard = ComGuard::new()?;
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("Ses aygıtı numaralandırıcı oluşturulamadı: {e}"))?;
            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .map_err(|e| format!("Varsayılan ses aygıtı alınamadı: {e}"))?;
            let volume: IAudioEndpointVolume = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Ses uç noktası alınamadı: {e}"))?;
            Ok((guard, volume))
        }
    }

    pub fn get_master_volume() -> Result<f32, String> {
        let (_guard, volume) = endpoint_volume()?;
        unsafe {
            volume
                .GetMasterVolumeLevelScalar()
                .map_err(|e| format!("Mevcut ses seviyesi okunamadı: {e}"))
        }
    }

    pub fn set_master_volume(scalar: f32) -> Result<(), String> {
        let (_guard, volume) = endpoint_volume()?;
        let clamped = scalar.clamp(0.0, 1.0);
        unsafe {
            volume
                .SetMasterVolumeLevelScalar(clamped, std::ptr::null())
                .map_err(|e| format!("Ses seviyesi ayarlanamadı: {e}"))
        }
    }
}
