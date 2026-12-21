//! Draws the key images off screen: an egui context of its own paints all
//! changed keys into one texture, which is read back without waiting for the
//! graphics card. So a key shows exactly what the Touch tab shows.

use std::sync::mpsc::Receiver;

use dmxcraft_core::venue::model::Blob;
use dmxcraft_output::streamdeck::{RgbImage, Target};
use eframe::egui::{self, pos2, vec2, Rect};
use eframe::egui_wgpu::{self, wgpu};

use super::look::{paint_dial, paint_key, paint_page_name, KeyLook};
use crate::ui::theme;

/// Width of the texture all images of a turn are placed in.
const ATLAS_W: u32 = 1024;
/// Distance between the images (nothing bleeds into the neighbor).
const GAP: u32 = 2;
/// Images on keys are reduced to this size once (smooth edges).
const IMAGE_PX: u32 = 256;

/// What to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Key(Box<KeyLook>),
    Dial(Box<KeyLook>),
    /// Window of the Neo.
    PageName(String),
}

impl Picture {
    fn image(&self) -> Option<&Blob> {
        match self {
            Picture::Key(l) => l.image.as_ref(),
            _ => None,
        }
    }
}

/// An image for a place on a device.
#[derive(Clone, Debug)]
pub struct Job {
    pub serial: String,
    pub target: Target,
    pub size: [u32; 2],
    pub picture: Picture,
}

/// Finished image.
pub struct Done {
    pub serial: String,
    pub target: Target,
    pub image: RgbImage,
}

/// Images the graphics card is working on.
struct Reading {
    buffer: wgpu::Buffer,
    ready: Receiver<bool>,
    row_bytes: u32,
    places: Vec<(Job, [u32; 2])>,
}

pub struct KeyRenderer {
    ctx: egui::Context,
    renderer: egui_wgpu::Renderer,
    /// Images on keys. The data is kept, so an equal address always means the
    /// same image.
    textures: Vec<(Blob, egui::TextureHandle)>,
    reading: Option<Reading>,
}

/// Places images in rows; returns the positions and the height.
fn arrange(sizes: &[[u32; 2]]) -> (Vec<[u32; 2]>, u32) {
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut out = Vec::with_capacity(sizes.len());
    for [w, h] in sizes {
        if x > 0 && x + w > ATLAS_W {
            x = 0;
            y += row + GAP;
            row = 0;
        }
        out.push([x, y]);
        x += w + GAP;
        row = row.max(*h);
    }
    (out, y + row)
}

/// Cuts an image out of the read-back texture (RGBA rows with padding).
fn cut_out(data: &[u8], row_bytes: u32, [x, y]: [u32; 2], [w, h]: [u32; 2]) -> RgbImage {
    RgbImage::from_fn(w, h, |ix, iy| {
        let i = ((y + iy) * row_bytes + (x + ix) * 4) as usize;
        image::Rgb([data[i], data[i + 1], data[i + 2]])
    })
}

impl KeyRenderer {
    pub fn new(device: &wgpu::Device) -> Self {
        let ctx = egui::Context::default();
        crate::ui::system_fonts::install(&ctx);
        theme::apply(&ctx);
        Self {
            ctx,
            renderer: egui_wgpu::Renderer::new(
                device,
                wgpu::TextureFormat::Rgba8Unorm,
                egui_wgpu::RendererOptions::default(),
            ),
            textures: Vec::new(),
            reading: None,
        }
    }

    /// Still working on the last images?
    pub fn busy(&self) -> bool {
        self.reading.is_some()
    }

    fn texture(&mut self, blob: &Blob) -> Option<egui::TextureHandle> {
        if let Some((_, t)) = self.textures.iter().find(|(b, _)| b == blob) {
            return Some(t.clone());
        }
        let img = image::load_from_memory(&blob.0).ok()?;
        let img = if img.width().min(img.height()) > IMAGE_PX {
            // the short side decides: the image may be cropped to fill the key
            let k = f64::from(IMAGE_PX) / f64::from(img.width().min(img.height()));
            let side = |v: u32| (f64::from(v) * k).round() as u32;
            img.resize(
                side(img.width()),
                side(img.height()),
                image::imageops::FilterType::Triangle,
            )
        } else {
            img
        }
        .to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let tex = self.ctx.load_texture(
            "key_image",
            egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
            egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear)),
        );
        self.textures.push((blob.clone(), tex.clone()));
        Some(tex)
    }

    /// Draw images; [`Self::finished`] delivers them.
    pub fn start(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, jobs: Vec<Job>) {
        if jobs.is_empty() || self.busy() {
            return;
        }
        let sizes: Vec<[u32; 2]> = jobs.iter().map(|j| j.size).collect();
        let (places, height) = arrange(&sizes);
        let size = [ATLAS_W, height.max(1)];
        let textures: Vec<Option<egui::TextureHandle>> = jobs
            .iter()
            .map(|j| j.picture.image().cloned().and_then(|b| self.texture(&b)))
            .collect();

        // paint
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                vec2(size[0] as f32, size[1] as f32),
            )),
            max_texture_side: Some(device.limits().max_texture_dimension_2d as usize),
            ..Default::default()
        };
        let out = self.ctx.run_ui(input, |ui| {
            let p = ui.painter();
            for ((job, at), tex) in jobs.iter().zip(&places).zip(&textures) {
                let rect = Rect::from_min_size(
                    pos2(at[0] as f32, at[1] as f32),
                    vec2(job.size[0] as f32, job.size[1] as f32),
                );
                match &job.picture {
                    Picture::Key(l) => paint_key(p, rect, 0.0, l, tex.as_ref()),
                    Picture::Dial(l) => paint_dial(p, rect, 0.0, l),
                    Picture::PageName(name) => paint_page_name(p, rect, name),
                }
            }
        });
        let shapes = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        let mut delta = out.textures_delta;
        for (id, images) in delta.set.drain() {
            for image in images {
                self.renderer.update_texture(device, queue, id, &image);
            }
        }

        // render
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stream deck keys"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: out.pixels_per_point,
        };
        let mut enc = device.create_command_encoder(&Default::default());
        let mut commands = self
            .renderer
            .update_buffers(device, queue, &mut enc, &shapes, &screen);
        {
            let mut pass = enc
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("stream deck keys"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, &shapes, &screen);
        }

        // copy to where the program can read it
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let row_bytes = (size[0] * 4).div_ceil(align) * align;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stream deck readback"),
            size: u64::from(row_bytes * size[1]),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row_bytes),
                    rows_per_image: Some(size[1]),
                },
            },
            target.size(),
        );
        commands.push(enc.finish());
        queue.submit(commands);
        for id in delta.free.drain() {
            self.renderer.free_texture(&id);
        }
        let (tx, ready) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r.is_ok());
        });
        self.reading = Some(Reading {
            buffer,
            ready,
            row_bytes,
            places: jobs.into_iter().zip(places).collect(),
        });
    }

    /// Images that are finished since the last call (without waiting).
    /// `None` = they got lost and have to be drawn again.
    pub fn finished(&mut self, device: &wgpu::Device) -> Option<Vec<Done>> {
        let Some(r) = &self.reading else {
            return Some(Vec::new());
        };
        let _ = device.poll(wgpu::PollType::Poll);
        let ok = match r.ready.try_recv() {
            Ok(ok) => ok,
            Err(std::sync::mpsc::TryRecvError::Empty) => return Some(Vec::new()),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => false,
        };
        let r = self.reading.take().filter(|_| ok)?;
        let data = r.buffer.slice(..).get_mapped_range().ok()?;
        let done = r.places.into_iter().map(|(job, at)| Done {
            image: cut_out(&data, r.row_bytes, at, job.size),
            serial: job.serial,
            target: job.target,
        });
        Some(done.collect())
    }

    /// Forget the images of keys that are no longer in use.
    pub fn keep_images(&mut self, used: impl Fn(&Blob) -> bool) {
        self.textures.retain(|(b, _)| used(b));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_are_arranged_without_overlap() {
        let sizes = vec![[96, 96]; 32];
        let (at, h) = arrange(&sizes);
        assert!(h <= 4 * (96 + GAP));
        for (i, a) in at.iter().enumerate() {
            assert!(a[0] + 96 <= ATLAS_W && a[1] + 96 <= h);
            for b in &at[i + 1..] {
                assert!(a[0].abs_diff(b[0]) >= 96 || a[1].abs_diff(b[1]) >= 96);
            }
        }
        assert_eq!(arrange(&[]).1, 0);
    }

    #[test]
    fn cut_out_skips_the_row_padding() {
        // 2×2 pixels in rows of 12 bytes
        let mut data = vec![0u8; 24];
        data[4..7].copy_from_slice(&[1, 2, 3]);
        data[16..19].copy_from_slice(&[7, 8, 9]);
        let img = cut_out(&data, 12, [1, 0], [1, 2]);
        assert_eq!(img.get_pixel(0, 0).0, [1, 2, 3]);
        assert_eq!(img.get_pixel(0, 1).0, [7, 8, 9]);
    }
}
