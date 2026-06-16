// use image::{DynamicImage, GenericImageView};
use wgpu::{
    AddressMode, Device, Extent3d, FilterMode, MipmapFilterMode, Sampler, SamplerDescriptor,
    SurfaceConfiguration, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor,
};

pub struct Texture {
    pub texture: wgpu::Texture,
    pub view: TextureView,
    pub sampler: Sampler,
}

impl Texture {
    pub const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;

    // pub fn from_bytes(
    //     device: &Device,
    //     queue: &Queue,
    //     bytes: &[u8],
    //     label: &str,
    // ) -> anyhow::Result<Self> {
    //     let img = image::load_from_memory(bytes)?;
    //     Self::from_image(device, queue, &img, label)
    // }

    // pub fn from_image(
    //     device: &Device,
    //     queue: &Queue,
    //     image: &DynamicImage,
    //     label: &str,
    // ) -> anyhow::Result<Self> {
    //     let rgba = image.to_rgba8();
    //     let dimensions = image.dimensions();

    //     let texture_size = Extent3d {
    //         width: dimensions.0,
    //         height: dimensions.1,
    //         depth_or_array_layers: 1,
    //     };
    //     let texture = device.create_texture(&TextureDescriptor {
    //         label: Some(label),
    //         size: texture_size,
    //         mip_level_count: 1,
    //         sample_count: 1,
    //         dimension: TextureDimension::D2,
    //         format: TextureFormat::Rgba8UnormSrgb,
    //         usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
    //         view_formats: &[],
    //     });
    //     queue.write_texture(
    //         TexelCopyTextureInfo {
    //             texture: &texture,
    //             mip_level: 0,
    //             origin: Origin3d::ZERO,
    //             aspect: TextureAspect::All,
    //         },
    //         &rgba,
    //         TexelCopyBufferLayout {
    //             offset: 0,
    //             bytes_per_row: Some(4 * dimensions.0),
    //             rows_per_image: Some(dimensions.1),
    //         },
    //         texture_size,
    //     );

    //     let view = texture.create_view(&TextureViewDescriptor::default());
    //     let sampler = device.create_sampler(&SamplerDescriptor {
    //         label: Some("Diffuse texture sampler"),
    //         address_mode_u: AddressMode::ClampToEdge,
    //         address_mode_v: AddressMode::ClampToEdge,
    //         address_mode_w: AddressMode::ClampToEdge,
    //         mag_filter: FilterMode::Linear,
    //         min_filter: FilterMode::Linear,
    //         mipmap_filter: MipmapFilterMode::Nearest,
    //         ..Default::default()
    //     });

    //     Ok(Self {
    //         texture,
    //         view,
    //         sampler,
    //     })
    // }

    pub fn create_depth_texture(device: &Device, surface_config: &SurfaceConfiguration) -> Self {
        let size = Extent3d {
            width: surface_config.width,
            height: surface_config.height,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Depth texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: Self::DEPTH_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&TextureViewDescriptor::default());

        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            lod_min_clamp: 0.0,
            lod_max_clamp: 100.0,
            ..Default::default()
        });

        Self {
            texture,
            view,
            sampler,
        }
    }
}
