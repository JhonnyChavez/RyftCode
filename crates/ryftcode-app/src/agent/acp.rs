//! ACP v1 stdio wire primitives. No process, filesystem or permission execution.
//! https://agentclientprotocol.com/protocol/v1/transports
//! https://agentclientprotocol.com/protocol/v1/initialization
//! https://agentclientprotocol.com/protocol/v1/prompt-turn
//! https://opencode.ai/docs/cli/acp/

use serde_json::{Value, json};
use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireError(pub &'static str);

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl Error for WireError {}

#[derive(Debug, PartialEq)]
pub enum Message {
    Response {
        id: Value,
        result: Value,
    },
    Error {
        id: Value,
        error: Value,
    },
    Notification {
        method: String,
        params: Value,
    },
    Request {
        id: Value,
        method: String,
        params: Value,
    },
}

fn valid_id(id: &Value) -> bool {
    id.is_string() || id.as_i64().is_some() || id.as_u64().is_some()
}

fn parse_message(value: Value) -> Result<Message, WireError> {
    let obj = value
        .as_object()
        .ok_or(WireError("message must be an object"))?;
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(WireError("invalid JSON-RPC version"));
    }
    let id = obj.get("id");
    if let Some(id) = id
        && !valid_id(id)
    {
        return Err(WireError("invalid request id"));
    }
    if let Some(method) = obj.get("method") {
        let method = method
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(WireError("invalid method"))?
            .to_owned();
        if obj.contains_key("result") || obj.contains_key("error") {
            return Err(WireError("method message contains response fields"));
        }
        let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));
        if !params.is_object() && !params.is_array() {
            return Err(WireError("invalid params"));
        }
        return Ok(match id {
            Some(id) => Message::Request {
                id: id.clone(),
                method,
                params,
            },
            None => Message::Notification { method, params },
        });
    }
    let id = id.ok_or(WireError("response missing id"))?.clone();
    match (obj.get("result"), obj.get("error")) {
        (Some(result), None) => Ok(Message::Response {
            id,
            result: result.clone(),
        }),
        (None, Some(error))
            if error.get("code").and_then(Value::as_i64).is_some()
                && error.get("message").and_then(Value::as_str).is_some() =>
        {
            Ok(Message::Error {
                id,
                error: error.clone(),
            })
        }
        _ => Err(WireError("invalid response")),
    }
}

/// Caller must bound the input chunk as well as the line size. After an error,
/// discard the decoder and close the transport; partial output must not be used.
pub struct Decoder {
    max_line_bytes: usize,
    buffer: Vec<u8>,
}

impl Decoder {
    pub fn new(max_line_bytes: usize) -> Self {
        Self {
            max_line_bytes,
            buffer: Vec::new(),
        }
    }

    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Message>, WireError> {
        let mut messages = Vec::new();
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            let terminated = part.last() == Some(&b'\n');
            let bytes = if terminated {
                &part[..part.len() - 1]
            } else {
                part
            };
            if bytes.len() > self.max_line_bytes.saturating_sub(self.buffer.len()) {
                return Err(WireError("ACP frame exceeds limit"));
            }
            self.buffer.extend_from_slice(bytes);
            if terminated {
                let value = serde_json::from_slice(&self.buffer)
                    .map_err(|_| WireError("invalid JSON frame"))?;
                messages.push(parse_message(value)?);
                self.buffer.clear();
            }
        }
        Ok(messages)
    }

    pub fn finish(&self) -> Result<(), WireError> {
        if self.buffer.is_empty() {
            Ok(())
        } else {
            Err(WireError("truncated ACP frame"))
        }
    }
}

pub fn encode(value: &Value, max_line_bytes: usize) -> Result<Vec<u8>, WireError> {
    let mut bytes = serde_json::to_vec(value).map_err(|_| WireError("cannot encode JSON"))?;
    if bytes.len() > max_line_bytes {
        return Err(WireError("ACP frame exceeds limit"));
    }
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn initialize(id: Value) -> Value {
    json!({"jsonrpc":"2.0", "id":id, "method":"initialize", "params":{
        "protocolVersion":1, "clientCapabilities":{
            "fs":{"readTextFile":false,"writeTextFile":false}, "terminal":false
        }, "clientInfo":{"name":"ryftcode","version":env!("CARGO_PKG_VERSION")}
    }})
}

pub fn validate_initialize(result: &Value) -> Result<(), WireError> {
    if result.get("protocolVersion").and_then(Value::as_u64) == Some(1) {
        Ok(())
    } else {
        Err(WireError("unsupported ACP protocol version"))
    }
}

pub fn session_new(id: Value, cwd: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"session/new","params":{"cwd":cwd,"mcpServers":[]}})
}
pub fn prompt(id: Value, session_id: &str, text: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"session/prompt","params":{"sessionId":session_id,"prompt":[{"type":"text","text":text}]}})
}
pub fn cancel(session_id: &str) -> Value {
    json!({"jsonrpc":"2.0","method":"session/cancel","params":{"sessionId":session_id}})
}
pub fn permission_cancelled(id: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":{"outcome":{"outcome":"cancelled"}}})
}
pub fn method_not_found(id: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}})
}

#[derive(Debug, PartialEq)]
pub struct Update {
    pub session_id: String,
    pub kind: String,
    pub payload: Value,
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str, WireError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(WireError("missing or invalid string field"))
}

pub fn parse_update(params: &Value) -> Result<Update, WireError> {
    let session_id = required_string(params, "sessionId")?.to_owned();
    let update = params
        .get("update")
        .filter(|v| v.is_object())
        .ok_or(WireError("invalid update"))?;
    let kind = required_string(update, "sessionUpdate")?.to_owned();
    Ok(Update {
        session_id,
        kind,
        payload: update.clone(),
    })
}

#[derive(Debug, PartialEq)]
pub struct Permission {
    pub session_id: String,
    pub tool_call: Value,
    pub options: Vec<PermissionOption>,
}
#[derive(Debug, PartialEq)]
pub struct PermissionOption {
    pub id: String,
    pub name: String,
    pub kind: String,
}
pub fn parse_permission(params: &Value) -> Result<Permission, WireError> {
    let session_id = required_string(params, "sessionId")?.to_owned();
    let tool_call = params
        .get("toolCall")
        .filter(|v| v.is_object())
        .ok_or(WireError("invalid tool call"))?;
    required_string(tool_call, "toolCallId")?;
    let options = params
        .get("options")
        .and_then(Value::as_array)
        .ok_or(WireError("invalid permission options"))?;
    let options = options
        .iter()
        .map(|option| {
            Ok(PermissionOption {
                id: required_string(option, "optionId")?.to_owned(),
                name: required_string(option, "name")?.to_owned(),
                kind: required_string(option, "kind")?.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, WireError>>()?;
    Ok(Permission {
        session_id,
        tool_call: tool_call.clone(),
        options,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fragmented_utf8_and_multiple_messages() {
        let mut decoder = Decoder::new(256);
        let bytes = "{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"text\":\"é\"}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n".as_bytes();
        let split = bytes.iter().position(|b| *b == 0xc3).unwrap() + 1;
        assert!(decoder.push(&bytes[..split]).unwrap().is_empty());
        assert_eq!(decoder.push(&bytes[split..]).unwrap().len(), 2);
        assert!(decoder.finish().is_ok());
    }
    #[test]
    fn rejects_oversize_truncated_and_invalid_frames() {
        assert!(Decoder::new(3).push(b"1234").is_err());
        let mut d = Decoder::new(20);
        d.push(b"{").unwrap();
        assert!(d.finish().is_err());
        assert!(Decoder::new(20).push(b"{}\n").is_err());
        assert!(
            Decoder::new(100)
                .push(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{},\"error\":{}}\n")
                .is_err()
        );
    }
    #[test]
    fn requests_are_structured_and_version_is_strict() {
        assert!(validate_initialize(&json!({"protocolVersion":1})).is_ok());
        assert!(validate_initialize(&json!({"protocolVersion":2})).is_err());
        let init = initialize(json!(1));
        assert_eq!(init["params"]["clientCapabilities"]["terminal"], false);
        assert_eq!(
            init["params"]["clientCapabilities"]["fs"]["readTextFile"],
            false
        );
        let request = session_new(json!(2), "C:\\a b\\project");
        assert_eq!(request["params"]["cwd"], "C:\\a b\\project");
        assert_eq!(
            prompt(json!(3), "s", "hello")["params"]["prompt"][0]["text"],
            "hello"
        );
        assert!(cancel("s").get("id").is_none());
        assert!(encode(&request, 8).is_err());
    }
    #[test]
    fn parses_update_and_permission_without_granting() {
        let update = parse_update(&json!({"sessionId":"s","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"hi"}}})).unwrap();
        assert_eq!(update.kind, "agent_message_chunk");
        let p = parse_permission(&json!({"sessionId":"s","toolCall":{"toolCallId":"t"},"options":[{"optionId":"deny","name":"Deny","kind":"reject_once"}]})).unwrap();
        assert_eq!(p.options[0].id, "deny");
        assert!(parse_permission(&json!({"sessionId":"s","toolCall":{},"options":[]})).is_err());
        assert_eq!(
            permission_cancelled(json!(4))["result"]["outcome"]["outcome"],
            "cancelled"
        );
    }
}
