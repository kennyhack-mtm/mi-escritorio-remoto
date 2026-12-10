use crate::auth::SessionAuth;
use crate::input::InputController;
use crate::protocol::{InputEvent, SignalMsg};
use futures_util::{SinkExt, StreamExt};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use webrtc::api::media_engine::{MediaEngine, MIME_TYPE_H264};
use webrtc::api::APIBuilder;
use webrtc::ice_transport::ice_candidate::RTCIceCandidateInit;
use webrtc::ice_transport::ice_credential_type::RTCIceCredentialType;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecCapability;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;
use webrtc::track::track_local::TrackLocal;

pub async fn run_host(
    device_id: String,
    server_ip: String,
    turn_user: String,
    turn_pass: String,
    session_pass: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ws_url = format!("ws://{}:8080/ws", server_ip);
    let (ws_stream, _) = connect_async(&ws_url).await?;
    let (mut ws_write, mut ws_read) = ws_stream.split();

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if ws_write.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    let register = SignalMsg {
        target_id: None,
        from_id: Some(device_id.clone()),
        msg_type: "register".to_string(),
        payload: serde_json::json!({}),
    };
    let _ = tx.send(serde_json::to_string(&register)?);

    let session_auth = Arc::new(SessionAuth::new(&session_pass));
    let mut active_pc: Option<Arc<webrtc::peer_connection::RTCPeerConnection>> = None;

    while let Some(Ok(Message::Text(text))) = ws_read.next().await {
        let signal: SignalMsg = match serde_json::from_str(&text) {
            Ok(s) => s,
            Err(_) => continue,
        };

        if signal.msg_type == "offer" {
            let remote_id = match signal.from_id {
                Some(id) => id,
                None => continue,
            };

            let provided_pass = signal.payload["password"].as_str().unwrap_or("");
            if !session_auth.verify(provided_pass) {
                let err_msg = SignalMsg {
                    target_id: Some(remote_id),
                    from_id: Some(device_id.clone()),
                    msg_type: "error".to_string(),
                    payload: serde_json::json!("Contraseña incorrecta"),
                };
                let _ = tx.send(serde_json::to_string(&err_msg)?);
                continue;
            }

            let mut m = MediaEngine::default();
            m.register_default_codecs()?;
            let api = APIBuilder::new().with_media_engine(m).build();

            let config = RTCConfiguration {
                ice_servers: vec![RTCIceServer {
                    urls: vec![
                        format!("stun:{}:3478", server_ip),
                        format!("turn:{}:3478", server_ip),
                    ],
                    username: turn_user.clone(),
                    credential: turn_pass.clone(),
                    credential_type: RTCIceCredentialType::Password,
                }],
                ..Default::default()
            };

            let pc = Arc::new(api.new_peer_connection(config).await?);

            let video_track = Arc::new(TrackLocalStaticSample::new(
                RTCRtpCodecCapability {
                    mime_type: MIME_TYPE_H264.to_owned(),
                    ..Default::default()
                },
                "video".to_owned(),
                "desktop-stream".to_owned(),
            ));
            pc.add_track(Arc::clone(&video_track) as Arc<dyn TrackLocal + Send + Sync>).await?;

            let (screen_w, screen_h) = xcap::Monitor::all()
                .ok()
                .and_then(|ms| ms.into_iter().find(|m| m.is_primary()))
                .map(|m| (m.width() as i32, m.height() as i32))
                .unwrap_or((1920, 1080));

            let controller = Arc::new(Mutex::new(InputController::new(screen_w, screen_h)));
            pc.on_data_channel(Box::new(move |dc| {
                let ctrl = Arc::clone(&controller);
                Box::pin(async move {
                    dc.on_message(Box::new(move |msg| {
                        if let Ok(t) = std::str::from_utf8(&msg.data) {
                            if let Ok(event) = serde_json::from_str::<InputEvent>(t) {
                                if let Ok(mut c) = ctrl.lock() {
                                    c.handle_event(event);
                                }
                            }
                        }
                        Box::pin(async {})
                    }));
                })
            }));

            let tx_ice = tx.clone();
            let remote_id_ice = remote_id.clone();
            let dev_id_ice = device_id.clone();
            pc.on_ice_candidate(Box::new(move |cand| {
                let tx_c = tx_ice.clone();
                let r_id = remote_id_ice.clone();
                let d_id = dev_id_ice.clone();
                Box::pin(async move {
                    if let Some(c) = cand {
                        if let Ok(init) = c.to_json() {
                            let msg = SignalMsg {
                                target_id: Some(r_id),
                                from_id: Some(d_id),
                                msg_type: "ice".to_string(),
                                payload: serde_json::to_value(init).unwrap_or_default(),
                            };
                            if let Ok(s) = serde_json::to_string(&msg) {
                                let _ = tx_c.send(s);
                            }
                        }
                    }
                })
            }));

            let offer: RTCSessionDescription = serde_json::from_value(signal.payload["sdp"].clone())?;
            pc.set_remote_description(offer).await?;
            let answer = pc.create_answer(None).await?;
            pc.set_local_description(answer.clone()).await?;

            let ans_msg = SignalMsg {
                target_id: Some(remote_id),
                from_id: Some(device_id.clone()),
                msg_type: "answer".to_string(),
                payload: serde_json::to_value(answer)?,
            };
            let _ = tx.send(serde_json::to_string(&ans_msg)?);

            let track_clone = Arc::clone(&video_track);
            tokio::spawn(async move {
                let _ = crate::capture::start_screen_capture(track_clone).await;
            });

            active_pc = Some(pc);
        } else if signal.msg_type == "ice" {
            if let Some(pc) = &active_pc {
                if let Ok(cand) = serde_json::from_value::<RTCIceCandidateInit>(signal.payload) {
                    let _ = pc.add_ice_candidate(cand).await;
                }
            }
        }
    }

    Ok(())
}
