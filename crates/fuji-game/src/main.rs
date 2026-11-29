use fuji_engine::{run, Camera, Game, Gfx, Mesh, MeshRenderer, Vec3, Vertex};

struct ForestGame {
    camera: Camera,
    cube: Mesh,
    renderer: MeshRenderer,
    angle: f32,
}

impl Game for ForestGame {
    fn new(gfx: &Gfx) -> Self {
        let camera = Camera::look_at(
            Vec3::new(3.0, 2.5, 4.0),
            Vec3::ZERO,
            gfx.aspect(),
        );

        Self {
            camera,
            cube: cube_mesh(&gfx.device),
            renderer: MeshRenderer::new(gfx),
            angle: 0.0,
        }
    }

    fn update(&mut self, dt: f32) {
        self.angle += dt * 0.6;
        let radius = 4.5;
        self.camera.eye = Vec3::new(
            self.angle.cos() * radius,
            2.5,
            self.angle.sin() * radius,
        );
        self.camera.target = Vec3::ZERO;
    }

    fn resize(&mut self, gfx: &Gfx, _width: u32, _height: u32) {
        self.camera.set_aspect(gfx.aspect());
    }

    fn render(
        &mut self,
        gfx: &Gfx,
        view: &fuji_engine::wgpu::TextureView,
        depth_view: &fuji_engine::wgpu::TextureView,
        encoder: &mut fuji_engine::wgpu::CommandEncoder,
    ) {
        let mut pass = encoder.begin_render_pass(&fuji_engine::wgpu::RenderPassDescriptor {
            label: Some("cube_pass"),
            color_attachments: &[Some(fuji_engine::wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: fuji_engine::wgpu::Operations {
                    load: fuji_engine::wgpu::LoadOp::Clear(fuji_engine::wgpu::Color {
                        r: 0.06,
                        g: 0.08,
                        b: 0.10,
                        a: 1.0,
                    }),
                    store: fuji_engine::wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(fuji_engine::wgpu::RenderPassDepthStencilAttachment {
                view: depth_view,
                depth_ops: Some(fuji_engine::wgpu::Operations {
                    load: fuji_engine::wgpu::LoadOp::Clear(1.0),
                    store: fuji_engine::wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });

        self.renderer
            .draw(&gfx.queue, &mut pass, &self.camera, &self.cube);
    }
}

fn cube_mesh(device: &fuji_engine::wgpu::Device) -> Mesh {
    // Face colors so the cube reads clearly in 3D.
    let vertices = [
        // +Z
        Vertex { position: [-0.5, -0.5, 0.5], color: [0.35, 0.75, 0.40] },
        Vertex { position: [0.5, -0.5, 0.5], color: [0.35, 0.75, 0.40] },
        Vertex { position: [0.5, 0.5, 0.5], color: [0.35, 0.75, 0.40] },
        Vertex { position: [-0.5, 0.5, 0.5], color: [0.35, 0.75, 0.40] },
        // -Z
        Vertex { position: [0.5, -0.5, -0.5], color: [0.25, 0.55, 0.30] },
        Vertex { position: [-0.5, -0.5, -0.5], color: [0.25, 0.55, 0.30] },
        Vertex { position: [-0.5, 0.5, -0.5], color: [0.25, 0.55, 0.30] },
        Vertex { position: [0.5, 0.5, -0.5], color: [0.25, 0.55, 0.30] },
        // +X
        Vertex { position: [0.5, -0.5, 0.5], color: [0.55, 0.80, 0.45] },
        Vertex { position: [0.5, -0.5, -0.5], color: [0.55, 0.80, 0.45] },
        Vertex { position: [0.5, 0.5, -0.5], color: [0.55, 0.80, 0.45] },
        Vertex { position: [0.5, 0.5, 0.5], color: [0.55, 0.80, 0.45] },
        // -X
        Vertex { position: [-0.5, -0.5, -0.5], color: [0.20, 0.45, 0.25] },
        Vertex { position: [-0.5, -0.5, 0.5], color: [0.20, 0.45, 0.25] },
        Vertex { position: [-0.5, 0.5, 0.5], color: [0.20, 0.45, 0.25] },
        Vertex { position: [-0.5, 0.5, -0.5], color: [0.20, 0.45, 0.25] },
        // +Y
        Vertex { position: [-0.5, 0.5, 0.5], color: [0.70, 0.90, 0.55] },
        Vertex { position: [0.5, 0.5, 0.5], color: [0.70, 0.90, 0.55] },
        Vertex { position: [0.5, 0.5, -0.5], color: [0.70, 0.90, 0.55] },
        Vertex { position: [-0.5, 0.5, -0.5], color: [0.70, 0.90, 0.55] },
        // -Y
        Vertex { position: [-0.5, -0.5, -0.5], color: [0.15, 0.30, 0.18] },
        Vertex { position: [0.5, -0.5, -0.5], color: [0.15, 0.30, 0.18] },
        Vertex { position: [0.5, -0.5, 0.5], color: [0.15, 0.30, 0.18] },
        Vertex { position: [-0.5, -0.5, 0.5], color: [0.15, 0.30, 0.18] },
    ];

    let indices: [u16; 36] = [
        0, 1, 2, 0, 2, 3, // +Z
        4, 5, 6, 4, 6, 7, // -Z
        8, 9, 10, 8, 10, 11, // +X
        12, 13, 14, 12, 14, 15, // -X
        16, 17, 18, 16, 18, 19, // +Y
        20, 21, 22, 20, 22, 23, // -Y
    ];

    Mesh::new(device, &vertices, &indices)
}

fn main() {
    run::<ForestGame>("fuji");
}
