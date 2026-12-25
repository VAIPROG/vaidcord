//! DAVE v1 control messages. The voice server prefixes inbound binary
//! packets with a sequence number, but outbound packets start with the opcode.
use super::{VoiceGatewayClient, VoiceGatewayNotice};
use crate::Error;
use davey::{DaveSession, ProposalsOperationType};
use serde_json::{Value, json};
use std::num::NonZeroU16;

pub(super) fn fail(e: impl std::fmt::Display) -> Error {
    Error::Voice(format!("DAVE: {e}"))
}

fn number(data: &Value, key: &str) -> Result<u16, Error> {
    data[key]
        .as_u64()
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| fail(key))
}

pub(super) async fn start(ws: &VoiceGatewayClient, session: &mut DaveSession) -> Result<(), Error> {
    let mut packet = vec![26];
    packet.extend(session.create_key_package().map_err(fail)?);
    ws.binary(packet).await
}

async fn restart(ws: &VoiceGatewayClient, s: &mut DaveSession) -> Result<(), Error> {
    s.reinit(NonZeroU16::MIN, s.user_id(), s.channel_id(), None)
        .map_err(fail)?;
    start(ws, s).await
}

pub(super) async fn handle(
    ws: &VoiceGatewayClient,
    s: &mut DaveSession,
    notice: VoiceGatewayNotice,
) -> Result<(), Error> {
    use VoiceGatewayNotice::{Dave, DaveBinary};
    let tid = match notice {
        Dave { op: 21, data } => {
            if number(&data, "protocol_version")? != 1 {
                return Err(fail("unsupported transition"));
            }
            number(&data, "transition_id")?
        }
        Dave { op: 22, data } => {
            s.execute_transition(number(&data, "transition_id")?)
                .map_err(fail)?;
            return Ok(());
        }
        Dave { op: 24, data } if data["epoch"] == 1 => {
            if number(&data, "protocol_version")? != 1 {
                return Err(fail("unsupported epoch"));
            }
            return restart(ws, s).await;
        }
        DaveBinary { op: 25, data } => return s.set_external_sender(&data).map_err(fail),
        DaveBinary { op: 27, data } => {
            let operation = match data.first() {
                Some(0) => ProposalsOperationType::APPEND,
                Some(1) => ProposalsOperationType::REVOKE,
                _ => return Err(fail("invalid proposal operation")),
            };
            if let Some(result) = s
                .process_proposals(operation, &data[1..], None)
                .map_err(fail)?
            {
                let mut packet = vec![28];
                packet.extend(result.commit);
                if let Some(welcome) = result.welcome {
                    packet.extend(welcome);
                }
                ws.binary(packet).await?;
            }
            return Ok(());
        }
        DaveBinary {
            op: op @ (29 | 30),
            data,
        } => {
            if data.len() < 3 {
                return Err(fail("truncated MLS transition"));
            }
            let id = u16::from_be_bytes([data[0], data[1]]);
            let ok = if op == 29 {
                s.process_commit(&data[2..]).is_ok()
            } else {
                s.process_welcome(&data[2..], None).is_ok()
            };
            if !ok {
                ws.send(json!({"op":31,"d":{"transition_id":id}})).await?;
                return restart(ws, s).await;
            }
            id
        }
        _ => return Ok(()),
    };
    s.prepare_transition(tid, 1).map_err(fail)?;
    if tid != 0 {
        ws.send(json!({"op":23,"d":{"transition_id":tid}})).await?;
    }
    Ok(())
}
