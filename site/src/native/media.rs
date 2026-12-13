//! Article clips are local. Only the clip the reader plays is materialized in the
//! device's media cache. The temporary file outlives the player, even on navigation.
use super::*;
use anyhow::{Context, Result};
use nativeview::{
    app::DirectHostHandle,
    view::{LeafNode, Match, table_fn},
};
use nativeview_filesystem::{DirectFilesystemClient, FilesystemBackend, StandardPathKind};
use nativeview_video::{DirectVideoClient, VideoPlayer, VideoPlayerConfig, VideoResizeMode};
use std::io::Write;
struct Player {
    session: u32,
    host: DirectHostHandle,
    _file: tempfile::NamedTempFile,
}
impl Player {
    fn start(host: &DirectHostHandle, clip: &[u8]) -> Result<Self> {
        let client = host
            .client::<DirectVideoClient>()
            .context("No video backend")?;
        let cache = host
            .client::<DirectFilesystemClient>()
            .context("No cache")?
            .standard_path(StandardPathKind::Cache)
            .map_err(|s| anyhow::anyhow!("No media cache ({s:?})"))?;
        std::fs::create_dir_all(&cache)?;
        let mut file = tempfile::Builder::new()
            .prefix("clip-")
            .suffix(".mp4")
            .tempfile_in(cache)?;
        file.write_all(clip)?;
        file.flush()?;
        let source = url::Url::from_file_path(file.path())
            .map_err(|_| anyhow::anyhow!("Invalid media location"))?;
        let session = client
            .create_session(VideoPlayerConfig {
                source_uri: source.into(),
                autoplay: true,
                muted: true,
                looping: true,
                allow_background_audio: false,
                volume: 0.,
                playback_rate: 1.,
                progress_interval_ms: 500,
            })
            .map_err(|s| anyhow::anyhow!("Unable to play the video ({s:?})"))?;
        Ok(Self {
            session,
            host: host.clone(),
            _file: file,
        })
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        if let Some(client) = self.host.client::<DirectVideoClient>() {
            let _ = client.close_session(self.session);
        }
    }
}
impl Ui {
    pub fn video(&self, source: &'static crate::article::Clip) -> Node {
        let clip = source.bytes;
        let label = source.label;
        let path = source.path;
        let player = LocalSignal::new(None::<Player>);
        let status = LocalSignal::new(None::<u32>);
        let host = nativeview::app::use_direct_host();
        let name = label.to_owned();
        let ui = self.clone();
        let path = path.to_owned();
        let controls = Match::new(
            move || status.get(),
            move |sid: &Option<u32>| {
                let Some(id) = *sid else {
                    let host = host.clone();
                    let play = ui.button("Play video", true, move || {
                        match Player::start(&host, clip) {
                            Ok(video) => {
                                let id = video.session;
                                player.set(Some(video));
                                status.set(Some(id))
                            }
                            Err(_) => status.set(Some(0)),
                        }
                    });
                    return any(play);
                };
                if id == 0 {
                    return any((
                        ui.small("Video playback is unavailable on this device."),
                        ui.link("Open video", &path),
                    ));
                }
                let height = if ui.compact() { 355. } else { 430. };
                let video = LeafNode::new()
                    .style(
                        col(0.)
                            .height_px(height)
                            .width_pct(100.)
                            .bg(rgb(0x16161A))
                            .border_radius(10.)
                            .overflow(Overflow::Hidden),
                    )
                    .with(table_fn(move |tx, node| {
                        tx.edit::<VideoPlayer>(node)
                            .session_id(id)
                            .fit(VideoResizeMode::Contain)
                            .controls(true);
                    }));
                let close = ui.button("Close video", false, move || {
                    status.set(None);
                    player.set(None)
                });
                any((video, close))
            },
        );
        node(self.panel()).children((text(name, 16., 565, self.ink.ink), controls))
    }
}
