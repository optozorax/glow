use glow::HasContext;

fn main() {
    unsafe {
        let (gl, _surface, _context, _window, _event_loop) = create_gl_context();

        println!("GL_VERSION: {}", gl.get_parameter_string(glow::VERSION));
        println!("GL_VENDOR: {}", gl.get_parameter_string(glow::VENDOR));
        println!("GL_RENDERER: {}", gl.get_parameter_string(glow::RENDERER));

        let query = gl.create_query().expect("failed to create query");

        gl.begin_query(glow::TIME_ELAPSED, query);
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.end_query(glow::TIME_ELAPSED);
        gl.finish();

        let available = gl.get_query_parameter_u32(query, glow::QUERY_RESULT_AVAILABLE);
        println!("QUERY_RESULT_AVAILABLE: {available}");

        let elapsed_ns = gl.get_query_parameter_u64(query, glow::QUERY_RESULT);
        println!("QUERY_RESULT: {elapsed_ns} ns");

        gl.delete_query(query);
    }
}

#[cfg(not(target_arch = "wasm32"))]
unsafe fn create_gl_context() -> (
    glow::Context,
    glutin::surface::Surface<glutin::surface::WindowSurface>,
    glutin::context::PossiblyCurrentContext,
    winit::window::Window,
    winit::event_loop::EventLoop<()>,
) {
    use glutin::{
        config::{ConfigTemplateBuilder, GlConfig},
        context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext},
        display::{GetGlDisplay, GlDisplay},
    };
    use glutin_winit::{DisplayBuilder, GlWindow};
    use raw_window_handle::HasWindowHandle;

    let event_loop = winit::event_loop::EventLoop::builder().build().unwrap();
    let window_attributes = winit::window::Window::default_attributes()
        .with_title("glow query readback MRE")
        .with_inner_size(winit::dpi::LogicalSize::new(16.0, 16.0))
        .with_visible(false);

    let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));
    let template = ConfigTemplateBuilder::new();

    let (window, gl_config) = display_builder
        .build(&event_loop, template, |configs| {
            configs
                .reduce(|accum, config| {
                    if config.num_samples() > accum.num_samples() {
                        config
                    } else {
                        accum
                    }
                })
                .unwrap()
        })
        .unwrap();

    let window = window.unwrap();
    let raw_window_handle = window.window_handle().map(Into::into).ok();
    let gl_display = gl_config.display();

    let context_attributes = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(glutin::context::Version {
            major: 4,
            minor: 1,
        })))
        .build(raw_window_handle);

    let not_current_context = gl_display
        .create_context(&gl_config, &context_attributes)
        .unwrap();

    let surface_attributes = window.build_surface_attributes(Default::default()).unwrap();
    let surface = gl_display
        .create_window_surface(&gl_config, &surface_attributes)
        .unwrap();

    let context = not_current_context.make_current(&surface).unwrap();
    let gl = glow::Context::from_loader_function_cstr(|symbol| gl_display.get_proc_address(symbol));

    (gl, surface, context, window, event_loop)
}
