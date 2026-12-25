use vaidcord::MockCord;

#[tokio::test]
async fn managed_mockcord() {
    let Ok(bin) = std::env::var("MOCKCORD_MANAGED_BIN") else {
        return;
    };
    for _ in 0..2 {
        let server = MockCord::launch(&bin).unwrap();
        assert!(MockCord::launch(&bin).is_err());
        server.inject_message(123, 42, "owned").await.unwrap();
    }
}
