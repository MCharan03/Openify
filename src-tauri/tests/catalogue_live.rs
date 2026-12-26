#[tokio::test]
#[ignore = "Uses five YouTube Data API searches with the current user's credential"]
async fn regional_catalogue() {
    for (language, query) in [
        ("Kannada", "Belageddu Kirik Party official"),
        ("Telugu", "Inkem Inkem Inkem Kaavaale official"),
        ("Hindi", "Kesariya Arijit Singh official"),
        ("Tamil", "Munbe Vaa official Tamil"),
        ("English", "Hello Adele official"),
    ] {
        let (first, second) = tokio::join!(
            pulsewave_lib::commands::search_youtube(query.into()),
            pulsewave_lib::commands::search_youtube(format!("  {}  ",query.to_uppercase()))
        );
        let response = first.unwrap();
        assert_eq!(response, second.unwrap());
        let items = response["items"].as_array().unwrap();
        assert!(!items.is_empty(), "{language}: no results");
        assert!(items.iter().all(|v| v["durationMs"].as_u64().unwrap_or(0) > 0));
        println!("{language}: {} candidates", items.len());
        for item in items.iter().take(2) {
            println!("{} {} {}", item["id"]["videoId"], item["snippet"]["title"], item["snippet"]["channelTitle"]);
        }
    }
}
