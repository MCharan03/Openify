use zeroize::Zeroizing;

type Secret = Zeroizing<Vec<u8>>;
type ResultKey<T> = Result<T, &'static str>;
const MISSING: &str = "Add a YouTube API key in Settings → Services.";

#[cfg(windows)]
mod vault {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{ERROR_CANCELLED, ERROR_NOT_FOUND},
        Security::Credentials::*,
    };

    #[cfg(not(test))]
    const TARGET: &str = "PulseWave/YouTube/DataAPI/v1";
    #[cfg(test)]
    static TARGET: std::sync::LazyLock<&str> =
        std::sync::LazyLock::new(|| format!("PulseWave/QA/{}", rand::random::<u128>()).leak());
    const ERROR: &str = "Windows Credential Manager is unavailable. Check your Windows session.";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn read() -> ResultKey<Option<Secret>> {
        let mut ptr = std::ptr::null_mut();
        // Windows owns the returned allocation until CredFree. Copy only the bounded blob.
        unsafe {
            if CredReadW(wide(&TARGET).as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) == 0 {
                return match std::io::Error::last_os_error().raw_os_error() {
                    Some(code) if code == ERROR_NOT_FOUND as i32 => Ok(None),
                    _ => Err(ERROR),
                };
            }
            let cred = &*ptr;
            let len = cred.CredentialBlobSize as usize;
            let result = if cred.CredentialBlob.is_null() || !(1..=256).contains(&len) {
                Err("Saved YouTube credential is invalid. Replace or remove it in Settings.")
            } else {
                let bytes = std::slice::from_raw_parts_mut(cred.CredentialBlob, len);
                let secret = Zeroizing::new(bytes.to_vec());
                zeroize::Zeroize::zeroize(bytes);
                Ok(Some(secret))
            };
            CredFree(ptr.cast());
            result
        }
    }

    pub fn save(key: &mut [u8]) -> ResultKey<()> {
        let mut target = wide(&TARGET);
        let mut user = wide("PulseWave");
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            UserName: user.as_mut_ptr(),
            CredentialBlob: key.as_mut_ptr(),
            CredentialBlobSize: key.len() as u32,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // All referenced buffers live through this synchronous call.
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            return Err("Windows could not save the YouTube credential.");
        }
        Ok(())
    }

    pub fn remove() -> ResultKey<()> {
        // Only this application's fixed generic credential is eligible for deletion.
        if unsafe { CredDeleteW(wide(&TARGET).as_ptr(), CRED_TYPE_GENERIC, 0) } == 0
            && std::io::Error::last_os_error().raw_os_error() != Some(ERROR_NOT_FOUND as i32)
        {
            return Err("Windows could not remove the YouTube credential.");
        }
        Ok(())
    }

    pub fn prompt(window: &tauri::WebviewWindow) -> ResultKey<Secret> {
        let caption = wide("PulseWave · YouTube Data API");
        let message = wide("Paste your YouTube API key in Password. PulseWave will check it with Google before saving.");
        let info = CREDUI_INFOW {
            cbSize: std::mem::size_of::<CREDUI_INFOW>() as u32,
            hwndParent: window.hwnd().map_err(|_| "Could not open key entry.")?.0 as _,
            pszMessageText: message.as_ptr(),
            pszCaptionText: caption.as_ptr(),
            hbmBanner: std::ptr::null_mut(),
        };
        let mut user = [0u16; 514];
        let label = wide("PulseWave");
        user[..label.len()].copy_from_slice(&label);
        let mut password = Zeroizing::new([0u16; 257]);
        // Never prefill a saved secret. CredUI must leave persistence to the validated write.
        let status = unsafe {
            CredUIPromptForCredentialsW(
                &info,
                wide(&TARGET).as_ptr(),
                std::ptr::null(),
                0,
                user.as_mut_ptr(),
                user.len() as u32,
                password.as_mut_ptr(),
                password.len() as u32,
                std::ptr::null_mut(),
                CREDUI_FLAGS_GENERIC_CREDENTIALS
                    | CREDUI_FLAGS_ALWAYS_SHOW_UI
                    | CREDUI_FLAGS_DO_NOT_PERSIST
                    | CREDUI_FLAGS_KEEP_USERNAME,
            )
        };
        if status == ERROR_CANCELLED {
            return Err("Key entry cancelled.");
        }
        if status != 0 {
            return Err("Windows could not open the credential dialog.");
        }
        let mut key = Zeroizing::new(Vec::with_capacity(256));
        for &unit in password.iter().take_while(|&&u| u != 0) {
            key.push(u8::try_from(unit).map_err(|_| "Invalid API key format.")?);
        }
        Ok(key)
    }
}

#[cfg(not(windows))]
mod vault {
    use super::*;
    pub fn read() -> ResultKey<Option<Secret>> {
        Ok(None)
    }
    pub fn prompt(_: &tauri::WebviewWindow) -> ResultKey<Secret> {
        Err("Key storage requires Windows.")
    }
    pub fn save(_: &mut [u8]) -> ResultKey<()> {
        Err("Key storage requires Windows.")
    }
    pub fn remove() -> ResultKey<()> {
        Err("Key storage requires Windows.")
    }
}

fn active() -> ResultKey<(&'static str, Secret)> {
    if let Some(key) = vault::read()? {
        return Ok(("windows", key));
    }
    for name in ["YouTube_Data_API_key", "PULSEWAVE_YOUTUBE_API_KEY"] {
        if let Ok(value) = std::env::var(name) {
            if !value.trim().is_empty() {
                return Ok(("environment", Zeroizing::new(value.into_bytes())));
            }
        }
    }
    Ok(("missing", Zeroizing::new(Vec::new())))
}

fn header(key: &[u8]) -> ResultKey<reqwest::header::HeaderValue> {
    let key = key.trim_ascii();
    if key.is_empty() {
        return Err(MISSING);
    }
    if key.len() > 256
        || !key
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err("Invalid YouTube API key format.");
    }
    let mut value =
        reqwest::header::HeaderValue::from_bytes(key).map_err(|_| "Invalid API key.")?;
    value.set_sensitive(true);
    Ok(value)
}

async fn request(key: &[u8], query: &str, limit: &str) -> ResultKey<serde_json::Value> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|_| "Could not initialize YouTube search.")?;
    let response = client
        .get("https://www.googleapis.com/youtube/v3/search")
        .header("X-Goog-Api-Key", header(key)?)
        .query(&[
            ("part", "snippet"),
            ("type", "video"),
            ("videoEmbeddable", "true"),
            ("videoSyndicated", "true"),
            ("maxResults", limit),
            ("q", query),
        ])
        .send()
        .await
        .map_err(|_| "Could not connect to YouTube. Check your network.")?;
    match response.status().as_u16() {
        200 => (),
        400 | 401 => return Err("Google rejected the API request. Check the key."),
        403 | 429 => {
            return Err("Check YouTube Data API v3 access, key restrictions and daily quota.")
        }
        _ => return Err("YouTube is unavailable. Try again later."),
    }
    let data: serde_json::Value = response
        .json()
        .await
        .map_err(|_| "Invalid YouTube response.")?;
    if !data["items"].is_array() {
        return Err("Invalid YouTube results.");
    }
    Ok(serde_json::json!({ "items": data["items"] }))
}

fn duration_seconds(raw: &str) -> Option<u64> {
    let mut seconds = 0u64;
    let mut digits = String::new();
    for c in raw.strip_prefix("PT")?.chars() {
        if c.is_ascii_digit() { digits.push(c); continue; }
        let unit = match c { 'H' => 3600, 'M' => 60, 'S' => 1, _ => return None };
        seconds = seconds.checked_add(digits.parse::<u64>().ok()?.checked_mul(unit)?)?;
        digits.clear();
    }
    (digits.is_empty() && seconds > 0).then_some(seconds)
}

async fn catalogue(key: &[u8], query: &str) -> ResultKey<serde_json::Value> {
    let mut data = request(key, query, "10").await?;
    let items = data["items"].as_array_mut().ok_or("Invalid YouTube results.")?;
    if items.is_empty() { return Ok(data); }
    let ids = items.iter().filter_map(|v| v["id"]["videoId"].as_str()).collect::<Vec<_>>().join(",");
    let details: serde_json::Value = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build().map_err(|_| "Could not initialize duration lookup.")?
        .get("https://www.googleapis.com/youtube/v3/videos")
        .header("X-Goog-Api-Key", header(key)?)
        .query(&[("part", "contentDetails,status"), ("id", ids.as_str())])
        .send().await.map_err(|_| "YouTube duration lookup failed.")?
        .error_for_status().map_err(|_| "YouTube could not verify video availability.")?
        .json().await.map_err(|_| "Invalid YouTube video details.")?;
    let info = details["items"].as_array().ok_or("Missing YouTube details.")?;
    items.retain_mut(|v| {
        let Some(row) = info.iter().find(|r| r["id"] == v["id"]["videoId"]) else { return false };
        if row["status"]["embeddable"] != true { return false; }
        let Some(seconds) = row["contentDetails"]["duration"].as_str().and_then(duration_seconds)
            else { return false };
        v["durationMs"] = serde_json::json!(seconds.saturating_mul(1000));
        true
    });
    Ok(data)
}

type Entry = std::sync::Arc<tokio::sync::OnceCell<(std::time::Instant, ResultKey<serde_json::Value>)>>;
type Cache = std::collections::HashMap<String, Entry>;
static CACHE: std::sync::LazyLock<std::sync::Mutex<Cache>> = std::sync::LazyLock::new(Default::default);

fn cache_entry(cache: &mut Cache, query: &str) -> Entry {
    cache.retain(|_, entry| entry.get().is_none_or(|(at, data)| {
        at.elapsed().as_secs() < if data.is_ok() { 600 } else { 5 }
    }));
    let normalized = query.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    if let Some(existing) = cache.get(&normalized) {
        return existing.clone();
    }
    if cache.len() >= 64 {
        if let Some(old) = cache.iter().filter_map(|(k,v)| v.get().map(|(at,_)| (k.clone(), *at)))
            .min_by_key(|(_,at)| *at) { cache.remove(&old.0); }
    }
    cache.entry(normalized).or_default().clone()
}

pub async fn search(query: &str) -> ResultKey<serde_json::Value> {
    let key = active()?.1;
    header(&key)?;
    let entry = cache_entry(&mut CACHE.lock().unwrap(), query);
    entry.get_or_init(|| async {
        let result = catalogue(&key, query).await;
        (std::time::Instant::now(), result)
    }).await.1.clone()
}

#[tauri::command]
pub fn youtube_key_status() -> ResultKey<&'static str> {
    Ok(active()?.0)
}

#[tauri::command]
pub async fn validate_youtube_key() -> ResultKey<()> {
    request(&active()?.1, "YouTube", "1").await?;
    Ok(())
}

#[tauri::command]
pub async fn save_youtube_key(window: tauri::WebviewWindow) -> ResultKey<()> {
    let mut key = tauri::async_runtime::spawn_blocking(move || vault::prompt(&window))
        .await
        .map_err(|_| "Windows key entry failed.")??;
    request(&key, "YouTube", "1").await?;
    vault::save(&mut key)?;
    CACHE.lock().unwrap().clear();
    Ok(())
}

#[tauri::command]
pub fn remove_youtube_key() -> ResultKey<()> {
    vault::remove()?;
    CACHE.lock().unwrap().clear();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_joins_equivalent_requests_and_expires_results() {
        let mut cache = Cache::new();
        let first = cache_entry(&mut cache, "  Munbe  Vaa");
        assert!(std::sync::Arc::ptr_eq(&first, &cache_entry(&mut cache, "munbe vaa")));
        first.set((std::time::Instant::now() - std::time::Duration::from_secs(601), Ok(serde_json::Value::Null))).unwrap();
        assert!(!std::sync::Arc::ptr_eq(&first, &cache_entry(&mut cache, "munbe vaa")));
        assert_eq!(duration_seconds("PT1H3M12S"), Some(3792));
        assert_eq!(duration_seconds("PT53S"), Some(53));
        assert_eq!(duration_seconds("PT"), None);
    }
    #[cfg(windows)]
    #[test]
    fn windows_credential_lifecycle() {
        assert!(vault::read().unwrap().is_none());
        for fixture in ["fixture_one", "fixture_two"] {
            vault::save(&mut fixture.as_bytes().to_vec()).unwrap();
            let stored = vault::read().unwrap().unwrap();
            assert!(stored.as_slice() == fixture.as_bytes());
            assert!(active().unwrap().0 == "windows");
        }
        vault::remove().unwrap();
        assert!(vault::read().unwrap().is_none());
        vault::remove().unwrap();
    }
    #[test]
    fn credential_header_is_sensitive_and_rejects_control_characters() {
        let value = header(b"fake_fixture-123").unwrap();
        assert!(value.is_sensitive());
        assert!(!format!("{value:?}").contains("fake_fixture"));
        assert!(header(b"  ").is_err());
        assert!(header(b"bad\r\nheader").is_err());
    }
}
