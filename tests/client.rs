mod common;
use common::*;
use serde_json::json;
use tdarr_mcp::tdarr::client::{CrudRequest, TdarrClient};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn serve(reply: Reply) -> MockServer {
    let server = MockServer::start().await;
    let (status, body, content_type) = reply;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(status).set_body_raw(body.into_bytes(), content_type))
        .mount(&server)
        .await;
    server
}

fn header(r: &wiremock::Request, name: &str) -> Option<String> {
    r.headers.get(name).map(|v| v.to_str().unwrap().to_string())
}

#[tokio::test]
async fn sends_the_api_key_as_x_api_key_and_strips_trailing_slashes_from_the_base_url() {
    let server = serve(json_reply(json!({"status": "ok"}))).await;
    let client = TdarrClient::new(&format!("{}//", server.uri()), "tapi_abc");
    client.get("/api/v2/status").await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.path(), "/api/v2/status");
    assert_eq!(
        header(&requests[0], "x-api-key").as_deref(),
        Some("tapi_abc")
    );
    assert_eq!(
        header(&requests[0], "accept").as_deref(),
        Some("application/json")
    );
    assert!(header(&requests[0], "content-type").is_none());
}

#[tokio::test]
async fn omits_the_api_key_header_when_no_key_is_configured() {
    let server = serve(json_reply(json!({}))).await;
    let client = TdarrClient::new(&server.uri(), "");
    client.get("/api/v2/status").await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert!(header(&requests[0], "x-api-key").is_none());
}

#[tokio::test]
async fn refuses_to_follow_redirects_so_the_api_key_never_reaches_another_origin() {
    let other = serve(json_reply(json!({}))).await;
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("location", format!("{}/steal", other.uri()).as_str()),
        )
        .mount(&server)
        .await;
    let client = TdarrClient::new(&server.uri(), "tapi_abc");
    for result in [
        client.get("/api/v2/status").await.map(|_| ()),
        client
            .post("/api/v2/get-res-stats", Some(json!({"data": {}})))
            .await
            .map(|_| ()),
        client
            .fetch_text("/api/v2/get-server-log")
            .await
            .map(|_| ()),
    ] {
        assert_eq!(result.unwrap_err().to_string(), "TypeError: fetch failed");
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
    assert!(other.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn sets_a_json_content_type_for_posts_with_a_body() {
    let server = serve(json_reply(json!({"ok": true}))).await;
    let client = TdarrClient::new(&server.uri(), "tapi_abc");
    client
        .post("/api/v2/get-res-stats", Some(json!({"data": {"a": 1}})))
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].method.to_string(), "POST");
    assert_eq!(
        header(&requests[0], "content-type").as_deref(),
        Some("application/json")
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&requests[0].body).unwrap(),
        json!({"data": {"a": 1}})
    );
}

#[tokio::test]
async fn posts_without_a_body_send_no_content_type() {
    let server = serve(text_reply("ok")).await;
    let client = TdarrClient::new(&server.uri(), "");
    client.post("/api/v2/sync-plugins", None).await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert!(requests[0].body.is_empty());
    assert!(header(&requests[0], "content-type").is_none());
}

#[tokio::test]
async fn returns_text_for_non_json_responses() {
    let server = serve(text_reply("line one\nline two")).await;
    let client = TdarrClient::new(&server.uri(), "");
    assert_eq!(
        client.get("/api/v2/get-server-log").await.unwrap(),
        json!("line one\nline two")
    );
}

#[tokio::test]
async fn falls_back_to_text_for_invalid_json() {
    let server = serve((200, "{not json".into(), "application/json")).await;
    let client = TdarrClient::new(&server.uri(), "");
    assert_eq!(
        client.get("/api/v2/status").await.unwrap(),
        json!("{not json")
    );
}

#[tokio::test]
async fn treats_an_empty_body_as_success() {
    let server = serve(text_reply("")).await;
    let client = TdarrClient::new(&server.uri(), "");
    assert_eq!(
        client.post("/api/v2/sync-plugins", None).await.unwrap(),
        json!({"success": true})
    );
}

#[tokio::test]
async fn treats_a_204_as_success() {
    let server = serve((204, String::new(), "text/plain")).await;
    let client = TdarrClient::new(&server.uri(), "");
    assert_eq!(
        client.get("/api/v2/status").await.unwrap(),
        json!({"success": true})
    );
}

#[tokio::test]
async fn fetch_text_returns_the_body_even_for_json_content() {
    let server = serve(json_reply(json!({"a": 1}))).await;
    let client = TdarrClient::new(&server.uri(), "");
    assert_eq!(
        client.fetch_text("/api/v2/get-server-log").await.unwrap(),
        r#"{"a":1}"#
    );
}

#[tokio::test]
async fn throws_with_the_status_and_response_body_on_a_non_2xx() {
    let server = serve(error_reply(400, "bad library id")).await;
    let client = TdarrClient::new(&server.uri(), "");
    let e = client.get("/api/v2/status").await.unwrap_err();
    assert_eq!(e.to_string(), "Error: 400 Bad Request: bad library id");
}

#[tokio::test]
async fn wraps_a_timeout_in_a_readable_error() {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_millis(500)))
        .mount(&server)
        .await;
    let client = TdarrClient::new(&server.uri(), "").with_timeout_ms(5);
    let e = client.get("/api/v2/status").await.unwrap_err();
    assert_eq!(e.to_string(), "Error: Tdarr request timed out after 5ms");
}

#[tokio::test]
async fn reports_a_refused_connection_as_a_failed_fetch() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let client = TdarrClient::new(&uri, "");
    let e = client.get("/api/v2/status").await.unwrap_err();
    assert_eq!(e.to_string(), "TypeError: fetch failed");
}

#[tokio::test]
async fn cruddb_posts_a_data_envelope_and_omits_absent_optional_fields() {
    let server = serve(json_reply(json!([]))).await;
    let client = TdarrClient::new(&server.uri(), "");
    client
        .cruddb(CrudRequest {
            collection: "FlowsJSONDB",
            mode: "getAll",
            doc_id: None,
        })
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.path(), "/api/v2/cruddb");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&requests[0].body).unwrap(),
        json!({"data": {"collection": "FlowsJSONDB", "mode": "getAll"}})
    );
}

#[tokio::test]
async fn cruddb_passes_doc_id_through_for_get_by_id() {
    let server = serve(json_reply(json!({"_id": "x"}))).await;
    let client = TdarrClient::new(&server.uri(), "");
    client
        .cruddb(CrudRequest {
            collection: "FileJSONDB",
            mode: "getById",
            doc_id: Some("/media/a.mkv"),
        })
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&requests[0].body).unwrap()["data"],
        json!({"collection": "FileJSONDB", "mode": "getById", "docID": "/media/a.mkv"})
    );
}
