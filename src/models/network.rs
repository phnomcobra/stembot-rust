use serde::{Deserialize, Serialize};

use crate::models::control::{ControlForm, Hop};
use crate::models::crypto::KeyDistribution;
use crate::models::routing::Route;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn gen_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn unix_now_opt() -> Option<f64> {
    Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64(),
    )
}

fn unix_now_f64() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

// ── Individual network message structs ───────────────────────────────────────
// These structs do NOT carry a `type` field; it is encoded by the
// `NetworkMessageVariant` tagged enum when serialised.
// All Option fields serialize as null (no skip_serializing_if) to match
// the Python protocol wire format.

/// Simple connectivity check message.
/// Maps to Python's `Ping(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Ping {
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

/// Request to retrieve pending messages from an agent.
/// Maps to Python's `NetworkMessagesRequest(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkMessagesRequest {
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub limit: Option<u64>,
    pub max_message_size: Option<u64>,
    pub network_whitelist: Option<Vec<String>>,
    pub control_whitelist: Option<Vec<String>>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExchangeKeys {
    #[serde(default)]
    pub distributions: Vec<KeyDistribution>,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

/// Acknowledgement of a received message.
/// Maps to Python's `Acknowledgement(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Acknowledgement {
    pub ack_type: String,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub forwarded: Option<String>,
    pub error: Option<String>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

impl Default for Acknowledgement {
    fn default() -> Self {
        Self {
            ack_type: "ping".to_string(),
            src: String::new(),
            dest: None,
            isrc: None,
            timestamp: None,
            forwarded: None,
            error: None,
            objuuid: None,
            coluuid: None,
        }
    }
}

/// Advertisement of routes known by an agent.
/// Maps to Python's `Advertisement(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Advertisement {
    pub agtuuid: String,
    #[serde(default)]
    pub routes: Vec<Route>,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

/// Response to a NetworkMessagesRequest containing pending messages.
/// Maps to Python's `NetworkMessagesResponse(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NetworkMessagesResponse {
    #[serde(default)]
    pub messages: Vec<NetworkMessage>,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

/// Response indicating a ticket has been traced through the network.
/// Maps to Python's `TicketTraceResponse(NetworkMessage)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketTraceResponse {
    pub tckuuid: String,
    pub network_ticket_type: String,
    #[serde(default = "unix_now_f64")]
    pub hop_time: f64,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

impl TicketTraceResponse {
    /// Returns a `Hop` representing this trace response.
    /// Maps to the `hop` property in Python's `TicketTraceResponse`.
    pub fn hop(&self) -> Hop {
        Hop {
            agtuuid: self.src.clone(),
            hop_time: self.hop_time,
            type_str: self.network_ticket_type.clone(),
        }
    }
}

impl Default for TicketTraceResponse {
    fn default() -> Self {
        Self {
            tckuuid: String::new(),
            network_ticket_type: String::new(),
            hop_time: 0.0,
            src: String::new(),
            dest: None,
            isrc: None,
            timestamp: None,
            objuuid: None,
            coluuid: None,
        }
    }
}

/// A ticket for asynchronous message delivery across the network.
/// Maps to Python's `NetworkTicket(NetworkMessage)`.
///
/// Used for both `TICKET_REQUEST` and `TICKET_RESPONSE` variants in
/// `NetworkMessageVariant` — the type is encoded by the variant tag.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTicket {
    #[serde(default = "gen_uuid")]
    pub tckuuid: String,
    pub form: ControlForm,
    #[serde(default)]
    pub tracing: bool,
    #[serde(default)]
    pub src: String,
    pub dest: Option<String>,
    pub isrc: Option<String>,
    #[serde(default = "unix_now_opt")]
    pub timestamp: Option<f64>,
    pub create_time: Option<f64>,
    pub service_time: Option<f64>,
    pub error: Option<String>,
    pub objuuid: Option<String>,
    pub coluuid: Option<String>,
}

// ── Tagged union of all network message variants ──────────────────────────────

/// Internally-tagged union of all network message types.
///
/// Serialises as `{ "type": "<type>", ...fields }`.
/// Tag values are lowercase to match Python's StrEnum wire format.
/// Used as the element type of `NetworkMessagesResponse::messages`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum NetworkMessage {
    #[serde(rename = "ping")]
    Ping(Ping),
    #[serde(rename = "messages_request")]
    MessagesRequest(NetworkMessagesRequest),
    #[serde(rename = "exchange_keys")]
    ExchangeKeys(ExchangeKeys),
    #[serde(rename = "messages_response")]
    MessagesResponse(NetworkMessagesResponse),
    #[serde(rename = "acknowledgement")]
    Acknowledgement(Acknowledgement),
    #[serde(rename = "advertisement")]
    Advertisement(Advertisement),
    #[serde(rename = "ticket_trace_response")]
    TicketTraceResponse(TicketTraceResponse),
    #[serde(rename = "ticket_request")]
    TicketRequest(NetworkTicket),
    #[serde(rename = "ticket_response")]
    TicketResponse(NetworkTicket),
}

impl Default for NetworkMessage {
    fn default() -> Self {
        Self::Ping(Ping::default())
    }
}

impl NetworkMessage {
    /// Return the wire-format type string for this variant.
    pub fn message_type(&self) -> &'static str {
        match self {
            Self::Ping(_) => "ping",
            Self::MessagesRequest(_) => "messages_request",
            Self::ExchangeKeys(_) => "exchange_keys",
            Self::MessagesResponse(_) => "messages_response",
            Self::Acknowledgement(_) => "acknowledgement",
            Self::Advertisement(_) => "advertisement",
            Self::TicketTraceResponse(_) => "ticket_trace_response",
            Self::TicketRequest(_) => "ticket_request",
            Self::TicketResponse(_) => "ticket_response",
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::control::{CommandArg, SyncProcess};
    use crate::models::crypto::KeyDistribution;

    fn assert_ser_eq(value: &impl Serialize, expected_json: &str) {
        let got: serde_json::Value = serde_json::to_value(value).unwrap();
        let exp: serde_json::Value = serde_json::from_str(expected_json).unwrap();
        assert_eq!(got, exp);
    }

    fn assert_deser_roundtrip<T>(json: &str)
    where
        T: serde::de::DeserializeOwned + Serialize,
    {
        let parsed: T = serde_json::from_str(json).unwrap();
        let got: serde_json::Value = serde_json::to_value(&parsed).unwrap();
        let exp: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(got, exp);
    }

    // ── Ping ──────────────────────────────────────────────────────────────────

    const PING_JSON: &str = concat!(
        r#"{"type":"ping","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null}"#
    );

    #[test]
    fn test_ser_ping() {
        let msg = NetworkMessage::Ping(Ping {
            src: "a1".into(),
            timestamp: Some(1000.0),
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, PING_JSON);
    }

    #[test]
    fn test_deser_ping() {
        assert_deser_roundtrip::<NetworkMessage>(PING_JSON);
    }

    // ── NetworkMessagesRequest ────────────────────────────────────────────────

    const MSGS_REQUEST_JSON: &str = concat!(
        r#"{"type":"messages_request","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""limit":null,"max_message_size":null,"network_whitelist":null,"control_whitelist":null,"objuuid":null,"coluuid":null}"#
    );

    #[test]
    fn test_ser_network_messages_request() {
        let msg = NetworkMessage::MessagesRequest(NetworkMessagesRequest {
            src: "a1".into(),
            timestamp: Some(1000.0),
            limit: None,
            max_message_size: None,
            network_whitelist: None,
            control_whitelist: None,
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, MSGS_REQUEST_JSON);
    }

    #[test]
    fn test_deser_network_messages_request() {
        assert_deser_roundtrip::<NetworkMessage>(MSGS_REQUEST_JSON);
    }

    #[test]
    fn test_deser_network_messages_request_no_limit_field() {
        // Wire messages from older peers may omit "limit" — must still parse.
        let json = concat!(
            r#"{"type":"messages_request","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
            r#""objuuid":null,"coluuid":null}"#
        );
        let parsed: NetworkMessage = serde_json::from_str(json).unwrap();
        if let NetworkMessage::MessagesRequest(req) = parsed {
            assert!(req.limit.is_none());
            assert!(req.max_message_size.is_none());
            assert!(req.network_whitelist.is_none());
            assert!(req.control_whitelist.is_none());
        } else {
            panic!("wrong variant");
        }
    }

    #[test]
    fn test_ser_network_messages_request_with_limit() {
        let msg = NetworkMessage::MessagesRequest(NetworkMessagesRequest {
            src: "a1".into(),
            timestamp: Some(1000.0),
            limit: Some(10),
            max_message_size: None,
            network_whitelist: None,
            control_whitelist: None,
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        let json = serde_json::to_string(&msg).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["limit"], 10);
    }

    #[test]
    fn test_ser_network_messages_request_with_max_message_size() {
        let msg = NetworkMessage::MessagesRequest(NetworkMessagesRequest {
            src: "a1".into(),
            timestamp: Some(1000.0),
            limit: None,
            max_message_size: Some(512),
            network_whitelist: None,
            control_whitelist: None,
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        let json = serde_json::to_string(&msg).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["max_message_size"], 512);
    }

    #[test]
    fn test_ser_network_messages_request_with_network_whitelist() {
        let msg = NetworkMessage::MessagesRequest(NetworkMessagesRequest {
            src: "a1".into(),
            timestamp: Some(1000.0),
            limit: None,
            max_message_size: None,
            network_whitelist: Some(vec!["ping".into(), "ticket_request".into()]),
            control_whitelist: None,
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        let json = serde_json::to_string(&msg).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            v["network_whitelist"],
            serde_json::json!(["ping", "ticket_request"])
        );
        assert_eq!(v["control_whitelist"], serde_json::Value::Null);
    }

    #[test]
    fn test_ser_network_messages_request_with_control_whitelist() {
        let msg = NetworkMessage::MessagesRequest(NetworkMessagesRequest {
            src: "a1".into(),
            timestamp: Some(1000.0),
            limit: None,
            max_message_size: None,
            network_whitelist: None,
            control_whitelist: Some(vec!["sync_process".into(), "get_peers".into()]),
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        let json = serde_json::to_string(&msg).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v["network_whitelist"], serde_json::Value::Null);
        assert_eq!(
            v["control_whitelist"],
            serde_json::json!(["sync_process", "get_peers"])
        );
    }

    #[test]
    fn test_deser_network_messages_request_with_whitelists() {
        let json = concat!(
            r#"{"type":"messages_request","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
            r#""limit":null,"network_whitelist":["ping"],"control_whitelist":["sync_process"],"#,
            r#""objuuid":null,"coluuid":null}"#
        );
        let parsed: NetworkMessage = serde_json::from_str(json).unwrap();
        if let NetworkMessage::MessagesRequest(req) = parsed {
            assert_eq!(
                req.network_whitelist.as_deref(),
                Some(["ping".to_string()].as_slice())
            );
            assert_eq!(
                req.control_whitelist.as_deref(),
                Some(["sync_process".to_string()].as_slice())
            );
        } else {
            panic!("wrong variant");
        }
    }

    // ── Acknowledgement ───────────────────────────────────────────────────────

    const ACK_PING_JSON: &str = concat!(
        r#"{"type":"acknowledgement","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"ack_type":"ping","forwarded":null,"error":null}"#
    );
    const ACK_ERROR_JSON: &str = concat!(
        r#"{"type":"acknowledgement","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"ack_type":"ticket_request","forwarded":null,"error":"timeout"}"#
    );
    const ACK_FORWARDED_JSON: &str = concat!(
        r#"{"type":"acknowledgement","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"ack_type":"ping","forwarded":"a2","error":null}"#
    );

    #[test]
    fn test_ser_acknowledgement_ping() {
        let msg = NetworkMessage::Acknowledgement(Acknowledgement {
            ack_type: "ping".to_string(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            dest: None,
            isrc: None,
            forwarded: None,
            error: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, ACK_PING_JSON);
    }

    #[test]
    fn test_ser_acknowledgement_with_error() {
        let msg = NetworkMessage::Acknowledgement(Acknowledgement {
            ack_type: "ticket_request".to_string(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            error: Some("timeout".into()),
            dest: None,
            isrc: None,
            forwarded: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, ACK_ERROR_JSON);
    }

    #[test]
    fn test_ser_acknowledgement_forwarded() {
        let msg = NetworkMessage::Acknowledgement(Acknowledgement {
            ack_type: "ping".to_string(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            forwarded: Some("a2".into()),
            dest: None,
            isrc: None,
            error: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, ACK_FORWARDED_JSON);
    }

    #[test]
    fn test_deser_acknowledgement_ping() {
        assert_deser_roundtrip::<NetworkMessage>(ACK_PING_JSON);
    }

    #[test]
    fn test_deser_acknowledgement_with_error() {
        assert_deser_roundtrip::<NetworkMessage>(ACK_ERROR_JSON);
    }

    #[test]
    fn test_deser_acknowledgement_forwarded() {
        assert_deser_roundtrip::<NetworkMessage>(ACK_FORWARDED_JSON);
    }

    // ── Advertisement ─────────────────────────────────────────────────────────

    const ADV_EMPTY_JSON: &str = concat!(
        r#"{"type":"advertisement","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"routes":[],"agtuuid":"a1"}"#
    );
    const ADV_ROUTES_JSON: &str = concat!(
        r#"{"type":"advertisement","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"#,
        r#""routes":[{"agtuuid":"a2","gtwuuid":"a1","weight":1,"objuuid":null,"coluuid":null}],"#,
        r#""agtuuid":"a1"}"#
    );

    #[test]
    fn test_ser_advertisement_empty_routes() {
        let msg = NetworkMessage::Advertisement(Advertisement {
            agtuuid: "a1".into(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            routes: vec![],
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, ADV_EMPTY_JSON);
    }

    #[test]
    fn test_ser_advertisement_with_routes() {
        use crate::models::routing::Route;
        let msg = NetworkMessage::Advertisement(Advertisement {
            agtuuid: "a1".into(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            routes: vec![Route {
                agtuuid: "a2".into(),
                gtwuuid: "a1".into(),
                weight: 1,
                objuuid: None,
                coluuid: None,
            }],
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, ADV_ROUTES_JSON);
    }

    #[test]
    fn test_deser_advertisement_empty_routes() {
        assert_deser_roundtrip::<NetworkMessage>(ADV_EMPTY_JSON);
    }

    #[test]
    fn test_deser_advertisement_with_routes() {
        assert_deser_roundtrip::<NetworkMessage>(ADV_ROUTES_JSON);
    }

    // ── NetworkMessagesResponse ───────────────────────────────────────────────

    const MSGS_RESP_EMPTY_JSON: &str = concat!(
        r#"{"type":"messages_response","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"messages":[]}"#
    );
    const MSGS_RESP_WITH_PING_JSON: &str = concat!(
        r#"{"type":"messages_response","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"#,
        r#""messages":[{"type":"ping","dest":null,"src":"b1","isrc":null,"timestamp":2000.0,"#,
        r#""objuuid":null,"coluuid":null}]}"#
    );

    #[test]
    fn test_ser_network_messages_response_empty() {
        let msg = NetworkMessage::MessagesResponse(NetworkMessagesResponse {
            src: "a1".into(),
            timestamp: Some(1000.0),
            messages: vec![],
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, MSGS_RESP_EMPTY_JSON);
    }

    #[test]
    fn test_ser_network_messages_response_with_ping() {
        let msg = NetworkMessage::MessagesResponse(NetworkMessagesResponse {
            src: "a1".into(),
            timestamp: Some(1000.0),
            messages: vec![NetworkMessage::Ping(Ping {
                src: "b1".into(),
                timestamp: Some(2000.0),
                dest: None,
                isrc: None,
                objuuid: None,
                coluuid: None,
            })],
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, MSGS_RESP_WITH_PING_JSON);
    }

    #[test]
    fn test_deser_network_messages_response_empty() {
        assert_deser_roundtrip::<NetworkMessage>(MSGS_RESP_EMPTY_JSON);
    }

    #[test]
    fn test_deser_network_messages_response_with_ping() {
        assert_deser_roundtrip::<NetworkMessage>(MSGS_RESP_WITH_PING_JSON);
    }

    // ── TicketTraceResponse ───────────────────────────────────────────────────

    const TTR_JSON: &str = concat!(
        r#"{"type":"ticket_trace_response","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"tckuuid":"t1","hop_time":1000.0,"#,
        r#""network_ticket_type":"ticket_request"}"#
    );

    #[test]
    fn test_ser_ticket_trace_response() {
        let msg = NetworkMessage::TicketTraceResponse(TicketTraceResponse {
            tckuuid: "t1".into(),
            network_ticket_type: "ticket_request".to_string(),
            hop_time: 1000.0,
            src: "a1".into(),
            timestamp: Some(1000.0),
            dest: None,
            isrc: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, TTR_JSON);
    }

    #[test]
    fn test_deser_ticket_trace_response() {
        assert_deser_roundtrip::<NetworkMessage>(TTR_JSON);
    }

    // ── NetworkTicket ─────────────────────────────────────────────────────────

    const NT_REQUEST_JSON: &str = concat!(
        r#"{"type":"ticket_request","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"tckuuid":"t1","error":null,"create_time":null,"#,
        r#""service_time":null,"tracing":false,"#,
        r#""form":{"type":"sync_process","error":null,"objuuid":null,"coluuid":null,"#,
        r#""timeout":15,"command":"ls /","stdout":null,"stderr":null,"#,
        r#""status":null,"start_time":null,"elapsed_time":null}}"#
    );
    const NT_RESPONSE_JSON: &str = concat!(
        r#"{"type":"ticket_response","dest":null,"src":"a1","isrc":null,"timestamp":1000.0,"#,
        r#""objuuid":null,"coluuid":null,"tckuuid":"t1","error":null,"create_time":null,"#,
        r#""service_time":0.5,"tracing":false,"#,
        r#""form":{"type":"sync_process","error":null,"objuuid":null,"coluuid":null,"#,
        r#""timeout":15,"command":"ls /","stdout":"bin\n","stderr":null,"#,
        r#""status":0,"start_time":1000.0,"elapsed_time":0.1}}"#
    );

    fn sync_ls_request() -> ControlForm {
        ControlForm::SyncProcess(SyncProcess {
            command: CommandArg::Single("ls /".into()),
            timeout: 15,
            stdout: None,
            stderr: None,
            status: None,
            start_time: None,
            elapsed_time: None,
            error: None,
            objuuid: None,
            coluuid: None,
        })
    }

    #[test]
    fn test_ser_network_ticket_request() {
        let msg = NetworkMessage::TicketRequest(NetworkTicket {
            tckuuid: "t1".into(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            form: sync_ls_request(),
            tracing: false,
            dest: None,
            isrc: None,
            create_time: None,
            service_time: None,
            error: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, NT_REQUEST_JSON);
    }

    #[test]
    fn test_ser_network_ticket_response() {
        let msg = NetworkMessage::TicketResponse(NetworkTicket {
            tckuuid: "t1".into(),
            src: "a1".into(),
            timestamp: Some(1000.0),
            service_time: Some(0.5),
            form: ControlForm::SyncProcess(SyncProcess {
                command: CommandArg::Single("ls /".into()),
                timeout: 15,
                stdout: Some("bin\n".into()),
                stderr: None,
                status: Some(0),
                start_time: Some(1000.0),
                elapsed_time: Some(0.1),
                error: None,
                objuuid: None,
                coluuid: None,
            }),
            tracing: false,
            dest: None,
            isrc: None,
            create_time: None,
            error: None,
            objuuid: None,
            coluuid: None,
        });
        assert_ser_eq(&msg, NT_RESPONSE_JSON);
    }

    #[test]
    fn test_deser_network_ticket_request() {
        assert_deser_roundtrip::<NetworkMessage>(NT_REQUEST_JSON);
    }

    #[test]
    fn test_deser_network_ticket_response() {
        assert_deser_roundtrip::<NetworkMessage>(NT_RESPONSE_JSON);
    }

    #[test]
    fn test_exchange_keys_matches_python_wire_shape() {
        let message = NetworkMessage::ExchangeKeys(ExchangeKeys {
            distributions: vec![KeyDistribution {
                b64_key: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".to_string(),
                objuuid: "auto-key".to_string(),
                ttl: 120.0,
            }],
            src: "agent-a".to_string(),
            dest: Some("agent-b".to_string()),
            isrc: Some("agent-a".to_string()),
            timestamp: Some(1000.0),
            objuuid: None,
            coluuid: None,
        });
        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(value["type"], "exchange_keys");
        assert_eq!(value["src"], "agent-a");
        assert_eq!(value["dest"], "agent-b");
        assert_eq!(
            value["distributions"][0],
            serde_json::json!({
                "b64_key": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
                "objuuid": "auto-key",
                "ttl": 120.0
            })
        );
        assert_deser_roundtrip::<NetworkMessage>(&serde_json::to_string(&message).unwrap());
    }
}
