use bytes::Bytes;
use openh264::encoder::{Encoder, EncoderConfig};
use openh264::formats::{RgbaSliceU8, YUVBuffer};
use openh264::OpenH264API;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;
use webrtc::media::Sample;
use webrtc::track::track_local::track_local_static_sample::TrackLocalStaticSample;
use xcap::Monitor;

const TARGET_FPS: u64 = 30;
const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;

pub async fn start_screen_capture(
    video_track: Arc<TrackLocalStaticSample>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let monitors = Monitor::all()?;
    let monitor = monitors
        .into_iter()
        .find(|m| m.is_primary())
        .or_else(|| Monitor::all().ok()?.into_iter().next())
        .ok_or("No se encontró ningún monitor disponible")?;

    let api = OpenH264API::from_source();
    let config = EncoderConfig::new()
        .set_bitrate_bps(2_500_000)
        .max_frame_rate(TARGET_FPS as f32)
        .enable_skip_frame(true);

    let mut encoder = Encoder::with_api_config(api, config)?;

    let frame_duration = Duration::from_millis(1000 / TARGET_FPS);
    let mut ticker = time::interval(frame_duration);

    loop {
        ticker.tick().await;

        let img = match monitor.capture_image() {
            Ok(frame) => frame,
            Err(_) => continue,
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

        let bitstream = match encoder.encode(&yuv) {
            Ok(bs) => bs,
            Err(_) => continue,
        };

        let h264_bytes = bitstream.to_vec();
        if h264_bytes.is_empty() {
            continue;
        }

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
