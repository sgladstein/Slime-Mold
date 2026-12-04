//! Static shader stats with no GPU (12-04, the planet light's cost on the
//! 1070). A WGSL file goes to SPIR-V the way wgpu's Vulkan backend writes
//! it (naga, index bounds restricted, loops bounded), then each named
//! compute entry point is built into a Vulkan pipeline and nothing is ever
//! submitted, so RADV's null device can compile it and print its stats:
//!
//! ```text
//! cd scripts/shader-stats && cargo build --release
//! VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json RADV_FORCE_FAMILY=navi21 \
//!   RADV_DEBUG=shaderstats target/release/shader-stats ../../src/world/view.wgsl base prep
//! ```
//!
//! Each pipeline prints its VGPRs, SGPRs, spills, instructions and VALU
//! count (AMD's ACO compiler, not NVIDIA's). The counts are static: every
//! branch counts once, however rarely it runs, so read a change's
//! difference against its base, and time a real cost on the 1070. The
//! game's own `larder-world` can't run on the null device: wgpu's device
//! creation submits work, and the null device has no queue (device lost).
//! The bind group layout is read off the shader: set 0, a uniform buffer
//! or a storage buffer per binding. So buffers in group 0 only: a shader
//! with `@group(1)` bindings gets the wrong layout, and a texture or
//! sampler binding fails at pipeline creation (Engine's review, 12-04).
use ash::vk;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: shader-stats FILE.wgsl [ENTRY ...] (default: every compute entry point)");
        std::process::exit(2);
    }
    let src = std::fs::read_to_string(&args[1]).expect("read the shader");
    let module = naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).expect("validate");
    let entries: Vec<String> = if args.len() > 2 {
        args[2..].to_vec()
    } else {
        module.entry_points.iter().filter(|e| e.stage == naga::ShaderStage::Compute).map(|e| e.name.clone()).collect()
    };
    // As wgpu-hal's Vulkan adapter sets them (robust buffer access present).
    let mut opts = naga::back::spv::Options::default();
    opts.lang_version = (1, 5);
    opts.bounds_check_policies = naga::proc::BoundsCheckPolicies {
        index: naga::proc::BoundsCheckPolicy::Restrict,
        buffer: naga::proc::BoundsCheckPolicy::Unchecked,
        image_load: naga::proc::BoundsCheckPolicy::Unchecked,
        binding_array: naga::proc::BoundsCheckPolicy::Unchecked,
    };
    opts.force_loop_bounding = true;
    opts.zero_initialize_workgroup_memory = naga::back::spv::ZeroInitializeWorkgroupMemoryMode::Native;
    let mut binds: Vec<(u32, vk::DescriptorType)> = Vec::new();
    for (_, g) in module.global_variables.iter() {
        if let Some(b) = &g.binding {
            let t = match g.space {
                naga::AddressSpace::Uniform => vk::DescriptorType::UNIFORM_BUFFER,
                _ => vk::DescriptorType::STORAGE_BUFFER,
            };
            binds.push((b.binding, t));
        }
    }
    unsafe {
        let entry = ash::Entry::load().expect("a Vulkan loader");
        let app = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_2);
        let inst = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app), None).expect("instance");
        let pd = *inst.enumerate_physical_devices().expect("devices").first().expect("no Vulkan device");
        let name = inst.get_physical_device_properties(pd).device_name_as_c_str().map(|c| c.to_string_lossy().into_owned()).unwrap_or_default();
        eprintln!("shader-stats: {name}");
        let prio = [1.0f32];
        let qi = [vk::DeviceQueueCreateInfo::default().queue_family_index(0).queue_priorities(&prio)];
        let dev = inst.create_device(pd, &vk::DeviceCreateInfo::default().queue_create_infos(&qi), None).expect("device");
        let lb: Vec<vk::DescriptorSetLayoutBinding> = binds.iter().map(|&(b, t)| vk::DescriptorSetLayoutBinding::default().binding(b).descriptor_type(t).descriptor_count(1).stage_flags(vk::ShaderStageFlags::COMPUTE)).collect();
        let dsl = dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&lb), None).expect("set layout");
        let dsls = [dsl];
        let pl = dev.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&dsls), None).expect("pipeline layout");
        for e in &entries {
            let po = naga::back::spv::PipelineOptions { shader_stage: naga::ShaderStage::Compute, entry_point: e.clone() };
            let words = naga::back::spv::write_vec(&module, &info, &opts, Some(&po)).expect("SPIR-V");
            let sm = dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None).expect("module");
            let cname = std::ffi::CString::new(e.as_str()).unwrap();
            eprintln!("=== {e} ({} SPIR-V words)", words.len());
            let st = vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::COMPUTE).module(sm).name(&cname);
            let ci = [vk::ComputePipelineCreateInfo::default().stage(st).layout(pl)];
            if let Err((_, r)) = dev.create_compute_pipelines(vk::PipelineCache::null(), &ci, None) {
                eprintln!("=== {e}: pipeline failed: {r:?}");
            }
        }
    }
}
