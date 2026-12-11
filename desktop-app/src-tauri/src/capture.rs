use bytes::Bytes;
use openh264::encoder::{Encoder, EncoderConfig};
use openh264::formats::{RgbaSliceU8, YUVBuffer};
use openh264::OpenH264API;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use webrtc::media::Sample;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;
use xcap::Monitor;

const TARGET_FPS: u64 = 30;
const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;

pub async fn start_screen_capture(
    video_track: Arc<TrackLocalStaticSample>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let frame_duration = Duration::from_millis(1000 / TARGET_FPS);
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(2);

    // Captura y codificación en un hilo dedicado (evita cruzar .await con tipos no-Send)
    std::thread::spawn(move || {
        let monitors = match Monitor::all() {
            Ok(m) => m,
            Err(_) => return,
        };
        let monitor = match monitors
            .into_iter()
            .find(|m| m.is_primary())
            .or_else(|| Monitor::all().ok()?.into_iter().next())
        {
            Some(m) => m,
            None => return,
        };

        let api = OpenH264API::from_source();
        let config = EncoderConfig::new()
            .set_bitrate_bps(2_500_000)
            .max_frame_rate(TARGET_FPS as f32)
            .enable_skip_frame(true);

        let mut encoder = match Encoder::with_api_config(api, config) {
            Ok(e) => e,
            Err(_) => return,
        };

        loop {
            let start = Instant::now();

            let img = match monitor.capture_image() {
                Ok(frame) => frame,
                Err(_) => {
                    std::thread::sleep(frame_duration);
                    continue;
                }
            };

            let (raw_rgba, width, height) = if img.width() > MAX_WIDTH || img.height() > MAX_HEIGHT {
                let resized = xcap::image::imageops::resize(
                    &img,
                    MAX_WIDTH,
                    MAX_HEIGHT,
                    xcap::image::imageops::FilterType::Triangle,
                );
                (resized.into_raw(), MAX_WIDTH as usize, MAX_HEIGHT as usize)
            } else {
                let w = (img.width() & !1) as usize;
                let h = (img.height() & !1) as usize;
                if w as u32 != img.width() || h as u32 != img.height() {
                    let cropped = xcap::image::imageops::crop_imm(&img, 0, 0, w as u32, h as u32).to_image();
                    (cropped.into_raw(), w, h)
                } else {
                    (img.into_raw(), w, h)
                }
            };

            let rgb_source = RgbaSliceU8::new(&raw_rgba, (width, height));
            let yuv = YUVBuffer::from_rgb_source(rgb_source);

            let h264_bytes = match encoder.encode(&yuv) {
                Ok(bs) => bs.to_vec(),
                Err(_) => continue,
            };

            if !h264_bytes.is_empty() && tx.blocking_send(h264_bytes).is_err() {
                break;
            }

            let elapsed = start.elapsed();
            if elapsed < frame_duration {
                std::thread::sleep(frame_duration - elapsed);
            }
        }
    });

    // Tarea asíncrona: recibe los frames ya codificados y los envía por WebRTC
    while let Some(h264_bytes) = rx.recv().await {
        let sample = Sample {
            data: Bytes::from(h264_bytes),
            duration: frame_duration,
            ..Default::default()
        };

        if video_track.write_sample(&sample).await.is_err() {
            break;
        }
    }

    Ok(())
}
