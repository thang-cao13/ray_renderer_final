
# Distributed Ray Tracing: Soft Shadows, Anti-Aliasing, and Depth of Field

CS116A Final Project

Option D - Distributed Ray Tracing

## 1. Project Overview

This project extends my existing Rust ray tracer by implementing
distributed ray tracing techniques to improve image quality and realism.

The main objectives are:

- Implement jittered supersampling for anti-aliasing.
- Implement rectangular area lights for soft shadows.
- Implement a thin-lens camera with adjustable aperture and focus distance.
- Implement glossy reflections through distributed reflection sampling.
- Analyze the relationship between sampling noise and rendering performance.

The scene contains five colored spheres at different distances from the
camera. Each sphere has different diffuse, specular, shininess,
reflectivity, and roughness properties.

The final studio scene also includes a ground plane, a vertical backdrop,
and a visible emissive rectangular ceiling light.

All ray generation, intersection calculations, shading, shadow testing,
sampling, and reflection calculations are implemented in Rust.

## 2. Final Results

### Final Studio Hero Image

![Final Studio Hero](renders/22_studio_hero.png)

The final image combines jittered supersampling, soft shadows,
depth of field, and glossy reflections.

Rendering configuration:

- Resolution: 2560 x 1440
- Camera samples per pixel: 256
- Area-light samples per shading point: 16
- Aperture radius: 0.25
- Focus target: Red sphere
- Primary camera rays: 943,718,400
- Triangle count: 0
- Rendering threads: 1
- Rendering time: 1851.988 seconds (30 minutes and 52 seconds)

### Before and After

| Before | After |
| --- | --- |
| ![Before](renders/21_studio_before.png) | ![After](renders/22_studio_hero.png) |
| Point light, pinhole camera, mirror reflections | Area light, thin-lens camera, glossy reflections, anti-aliasing |

Both images use the same camera position, viewing direction,
field of view, sphere geometry, ceiling geometry, and resolution.

The comparison demonstrates the combined visual effects of
distributed ray tracing.

## 3. Build and Run Instructions

### Requirements

- Rust and Cargo
- Git
- A terminal

The project was tested using rustc 1.97.1.

### Dependencies

- `glam`: Vector and matrix calculations.
- `image`: Image loading and PNG output.
- `rand`: Random sampling.

No external rendering engine is used.

### Build

From the root directory of the cloned repository:

```bash
cargo build --release
```

### Run

To generate all rendered images and experiments:

```bash
cargo run --release
```

The program saves rendered images in the `renders/` directory
and benchmark results in the `benchmarks/` directory.

Generating all images may take a considerable amount of time.

### Individual Rendering Modes

| Command | Description |
| --- | --- |
| `cargo run --release -- basic` | Baseline, anti-aliasing, soft shadows, and depth of field |
| `cargo run --release -- reflection` | No reflection, mirror reflection, and glossy reflection |
| `cargo run --release -- noise` | Noise-versus-samples experiment |
| `cargo run --release -- dof` | High-quality depth-of-field comparisons |
| `cargo run --release -- hero` | Original hero and baseline images |
| `cargo run --release -- final` | Original high-quality depth-of-field and hero images |
| `cargo run --release -- studio-preview` | Low-resolution studio preview |
| `cargo run --release -- studio` | Final high-resolution studio images |
| `cargo run --release -- all` | All rendering experiments |

For a quick demonstration, run:

```bash
cargo run --release -- studio-preview
```

To reproduce the final studio hero and before-and-after comparison:

```bash
cargo run --release -- studio
```

The final studio hero takes approximately 31 minutes on the
benchmark machine.

### Run Unit Tests

```bash
cargo test
```

### Check Compilation

```bash
cargo check
```

### Check Formatting

```bash
cargo fmt --check
```

## 4. Technical Implementation

### 4.1 Distributed Ray Tracing

Distributed ray tracing extends conventional ray tracing by
distributing ray samples across different sampling dimensions.

Instead of evaluating only one ray or direction, multiple samples
are used to approximate effects that depend on pixel area,
light-source area, lens aperture, and reflection direction.

The theoretical foundation is described by Cook, Porter,
and Carpenter [1].

In this project, distributed sampling is applied to:

- Pixel positions for anti-aliasing.
- Rectangular light surfaces for soft shadows.
- Circular lens apertures for depth of field.
- Reflection directions for glossy reflections.

Distributed ray tracing refers to distributing ray samples.
It does not refer to distributed computing or parallel processing.

### 4.2 Jittered Supersampling

Implemented in:

- `src/render.rs`
- `src/sampling.rs`

Conventional ray tracing generates one camera ray per pixel.
This can produce jagged edges when a pixel covers both an object
and the background.

Lecture 6 - Intro to Ray Tracing introduces the basic rendering
algorithm using one primary ray per pixel.

Jittered supersampling extends this algorithm by dividing each
pixel into smaller regions and generating a randomly offset
sample inside each region.

For an n x n sampling grid, the total number of samples is:

$$
N = n^2
$$

The final pixel color is calculated by averaging the sample colors:

$$
C_{pixel} = \frac{1}{N}\sum_{i=1}^{N} C_i
$$

Where:

- N is the total number of camera samples.
- C_i is the color returned by the i-th camera ray.

This implementation relates to stochastic sampling and
anti-aliasing described by Cook [2].

| Without Anti-Aliasing | With Anti-Aliasing |
| --- | --- |
| ![Baseline](renders/01_baseline.png) | ![Anti-Aliasing](renders/02_antialiasing.png) |
| 1 camera sample per pixel | 16 camera samples per pixel |

The additional samples reduce visible jagged edges around the spheres.

### 4.3 Rectangular Area Lights and Soft Shadows

Implemented in:

- `src/light.rs`
- `src/sampling.rs`
- `src/shading.rs`
- `src/scene.rs`

Lecture 9 - Shadows and Reflection introduces shadow rays
and visibility testing.

A point light has a single position. A shadow ray either reaches
the light or is blocked by an object, producing hard shadows.

A rectangular area light occupies a finite surface.

The position of a sample on the rectangular light can be expressed as:

$$
P(u,v) = C + (u-0.5)U + (v-0.5)V
$$

Where:

- C is the center of the rectangular light.
- U and V are the edge vectors.
- u and v are normalized sample coordinates.

Shadow rays are generated toward multiple sampled positions
on the light surface.

A shadow ray is considered blocked when an intersection occurs
between the shading point and the sampled light position.

The valid intersection range is:

$$
\epsilon < t < t_{light}
$$

A small epsilon value prevents the shadow ray from immediately
intersecting the surface from which it originated.

Some light samples may be blocked while others remain visible.
Averaging their lighting contributions produces partially
illuminated regions called penumbrae.

The sampled direct-light contribution can be expressed as:

$$
L_{direct} = \frac{1}{N}\sum_{i=1}^{N} V_i L_i
$$

Where:

- N is the number of light samples.
- V_i is the visibility of the sampled light position.
- L_i is its evaluated lighting contribution.

The method extends the shadow-ray algorithm from Lecture 9
and relates to distributed ray tracing [1] and area-light
sampling discussed in Physically Based Rendering [3].

| Hard Shadows | Soft Shadows |
| --- | --- |
| ![Hard Shadows](renders/02_antialiasing.png) | ![Soft Shadows](renders/03_soft_shadows.png) |
| Point light | Rectangular area light |

Both comparison images use 16 camera samples per pixel.

### 4.4 Thin-Lens Camera and Depth of Field

Implemented in:

- `src/camera.rs`
- `src/sampling.rs`
- `src/render.rs`

Lectures 5 and 6 introduce camera coordinate frames,
perspective projection, and primary ray generation.

A pinhole camera generates rays from a single camera position,
keeping objects at different distances in focus.

The thin-lens camera extends the pinhole camera by sampling
ray origins across a circular aperture instead.

First, a focal point is calculated on the focus plane.
A new ray origin is then sampled on the lens aperture.

The ray direction is calculated as:

$$
D = \frac{P_f-P_l}{\|P_f-P_l\|}
$$

Where:

- P_f is the focal point.
- P_l is the sampled lens position.
- D is the normalized ray direction.

Rays generated from different aperture positions converge
at the focal point.

Objects near the focus plane remain sharp, while objects
closer to or farther from the focus plane become blurred.

The aperture radius controls the amount of blur.
The focus distance controls the position of the focus plane.

An aperture radius of zero produces a pinhole camera.

The camera model relates to distributed ray tracing [1]
and the thin-lens camera described in Physically Based
Rendering [3].

| Depth of Field Disabled | Near Focus |
| --- | --- |
| ![Disabled](renders/16_dof_disabled.png) | ![Near](renders/17_dof_near_hq.png) |

| Middle Focus | Far Focus |
| --- | --- |
| ![Middle](renders/18_dof_middle_hq.png) | ![Far](renders/19_dof_far_hq.png) |

All four images use the same scene, resolution, lighting,
and camera sample count.

Only the aperture radius and focus distance change.

The near-focus image focuses on the red sphere.
The middle-focus image focuses on the green sphere.
The far-focus image focuses on the purple sphere.

### 4.5 Mirror and Glossy Reflections

Implemented in:

- `src/material.rs`
- `src/shading.rs`
- `src/sampling.rs`

Lecture 9 - Shadows and Reflection introduces the ideal
mirror reflection equation and recursive reflection rays.

For an incoming ray direction D and unit surface normal N,
the perfect reflection direction is:

$$
R = D - 2(D \cdot N)N
$$

A mirror reflection follows this exact direction.

For glossy reflections, the reflection direction is perturbed
using random samples around the perfect reflection direction.

The material roughness controls the spread of the sampled
reflection directions.

A roughness of zero produces a sharp mirror reflection.
Increasing roughness produces blurrier reflections.

The reflected color is combined with the local surface shading
using the material reflectivity.

Recursive reflection rays allow objects to reflect other
objects in the scene.

A maximum recursion depth prevents reflection rays from
bouncing indefinitely.

This approach extends the mirror reflection algorithm from
Lecture 9 and relates to distributed reflection sampling
introduced by Cook, Porter, and Carpenter [1].

| No Reflection | Mirror Reflection | Glossy Reflection |
| --- | --- | --- |
| ![None](renders/07_no_reflection.png) | ![Mirror](renders/08_mirror_reflection.png) | ![Glossy](renders/09_glossy_reflection.png) |

### 4.6 Visible Emissive Ceiling Light

Implemented in:

- `src/rectangle.rs`
- `src/material.rs`
- `src/main.rs`
- `src/shading.rs`

The original mathematical area light provides illumination
but does not have visible geometry.

A finite rectangular primitive was added to represent the
physical surface of the ceiling light.

Lecture 7 - Ray-Object Intersections introduces the
ray-plane intersection equation:

$$
t = \frac{(A-O)\cdot N}{D\cdot N}
$$

The rectangle extends the plane intersection algorithm
by adding finite boundaries.

The canonical rectangle lies on the plane y = 0,
with x and z coordinates between -0.5 and 0.5.

The local ray-plane intersection parameter is:

$$
t = -\frac{O_y}{D_y}
$$

Where:

- O is the ray origin.
- D is the ray direction.
- t is the ray intersection parameter.

An intersection is accepted only when the intersection
point lies inside the rectangle boundaries.

Transformation matrices scale and position the rectangle
in world coordinates.

An emissive material allows the rectangle to appear bright
when intersected by camera rays and reflection rays.

The mathematical area light occupies the same rectangular
region and provides sampled direct illumination.

This produces visible rectangular highlights on the spheres.

### 4.7 Local Surface Shading

Implemented in:

- `src/shading.rs`
- `src/material.rs`
- `src/light.rs`

The local shading model builds on Lecture 8 - Basic Shading.

Lambertian diffuse shading calculates the light contribution
using the angle between the surface normal and light direction:

$$
L_{diffuse} = k_d I \max(0,N\cdot L)
$$

Blinn-Phong specular shading uses the half vector between
the light direction and viewing direction:

$$
H = \frac{L+V}{\|L+V\|}
$$

The specular contribution is:

$$
L_{specular} = k_s I \max(0,N\cdot H)^p
$$

Where:

- k_d is the diffuse coefficient.
- k_s is the specular coefficient.
- I is the light intensity.
- N is the unit surface normal.
- L is the unit light direction.
- V is the unit viewing direction.
- H is the half vector.
- p is the shininess exponent.

Ambient illumination is also included to approximate
indirect illumination.

The final project extends this local shading model with
distributed light sampling and recursive glossy reflections.

## 5. Noise-Versus-Samples Experiment

### 5.1 Objective

The objective is to evaluate how increasing the number
of area-light samples affects image noise and rendering time.

The experiment uses:

- Resolution: 1280 x 720
- Camera samples per pixel: 1
- Aperture radius: 0
- Reflections: Disabled
- Geometry: Five spheres and one ground plane
- Triangle count: 0
- Light samples: 1, 4, 16, and 64
- Reference image: 256 light samples
- Benchmark repetitions: 3 per configuration
- Rendering threads: 1

The scene and camera remain unchanged.

Only the number of light samples changes.

### 5.2 Visual Comparison

![Noise Comparison](renders/14_noise_comparison.png)

From left to right:

1. 1 light sample
2. 4 light samples
3. 16 light samples
4. 64 light samples

The low-sample image contains visible stochastic noise,
especially around the shadow boundaries.

Increasing the number of samples produces smoother shadows
and more consistent illumination.

### 5.3 Error Measurement

Root Mean Squared Error (RMSE) is used to measure the
difference between each rendered image and the reference image.

$$
RMSE = \sqrt{\frac{1}{3WH}
\sum_{x,y,c}(I_{x,y,c}-R_{x,y,c})^2}
$$

Where:

- W and H are the image width and height.
- I is the comparison image.
- R is the reference image.
- c represents the RGB color channels.

The RGB values are normalized to the range [0, 1].

RMSE is calculated from the saved PNG images.

The 256-light-sample reference is a higher-sample approximation,
not an exact ground-truth solution.

### 5.4 Benchmark Results

| Light Samples | Run 1 (s) | Run 2 (s) | Run 3 (s) | Average (s) | RMSE |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0.104923 | 0.104647 | 0.104497 | 0.104689 | 0.038822 |
| 4 | 0.244296 | 0.249240 | 0.252894 | 0.248810 | 0.012416 |
| 16 | 0.815499 | 0.816362 | 0.808759 | 0.813540 | 0.004290 |
| 64 | 3.030266 | 3.025828 | 3.035366 | 3.030487 | 0.001716 |

Reference rendering time: 11.942 seconds.

### 5.5 Analysis

Increasing the number of light samples from 1 to 64
reduced RMSE from 0.038822 to 0.001716.

This represents an error reduction of approximately 95.58%.

However, average rendering time increased from 0.104689
seconds to 3.030487 seconds, approximately 28.95 times longer.

Using 16 light samples reduced RMSE by approximately 88.95%
relative to the single-sample image while requiring less
than one second of rendering time in this experiment.

For this scene, 16 light samples provide a reasonable
balance between image quality and rendering performance.

The results demonstrate the trade-off between stochastic
sampling noise and computational cost discussed by Cook [2].

The numerical results are measurements from my own renderer,
not reproduced numerical results from the paper.

Raw data:

[Noise Benchmark CSV](benchmarks/noise_benchmark.csv)

## 6. Depth-of-Field Performance

The depth-of-field experiment uses:

- Resolution: 1280 x 720
- Camera samples per pixel: 256
- Light samples: 16
- Triangle count: 0
- Rendering threads: 1

| Configuration | Aperture Radius | Focus Distance | Rendering Time (s) |
| --- | ---: | ---: | ---: |
| Disabled | 0.000 | 12.431 | 208.951400 |
| Near Focus | 0.650 | 9.545 | 216.262477 |
| Middle Focus | 0.650 | 12.431 | 214.334130 |
| Far Focus | 0.650 | 15.318 | 215.126085 |

The average rendering time with depth of field enabled
was approximately 215.24 seconds.

Compared with the disabled configuration, this represents
approximately 3.01% additional measured rendering time.

These results suggest that thin-lens sampling adds relatively
little rendering overhead when the number of camera samples
is already fixed at 256.

Changing the focus distance also produced only a small
difference in rendering time.

Each configuration was measured once, so the results should
be interpreted as observations rather than a precise estimate
of the isolated computational cost.

Raw data:

[Depth-of-Field Benchmark CSV](benchmarks/depth_of_field.csv)

## 7. Final Rendering Performance

### 7.1 Original Hero

![Original Hero](renders/15_hero.png)

| Configuration | Resolution | Camera Samples | Light Samples | Time (s) |
| --- | --- | ---: | ---: | ---: |
| Before | 1920 x 1080 | 1 | 1 | 0.233006 |
| Hero | 1920 x 1080 | 256 | 16 | 585.600799 |

Original hero rendering time:

9 minutes and 46 seconds.

### 7.2 Final Studio Hero

| Configuration | Resolution | Camera Samples | Light Samples | Time (s) |
| --- | --- | ---: | ---: | ---: |
| Studio Before | 2560 x 1440 | 1 | 1 | 0.611679 |
| Studio Hero | 2560 x 1440 | 256 | 16 | 1851.988032 |

Final studio hero rendering time:

30 minutes and 52 seconds.

The final studio hero required 943,718,400 primary camera rays,
excluding additional shadow and recursive reflection rays.

The increased rendering time results from the combination of
higher sample counts, area-light sampling, glossy reflections,
and additional scene geometry.

The original hero and studio hero use different resolutions,
materials, camera configurations, and geometry.

Therefore, their rendering times cannot be used to isolate
the computational cost of any single rendering technique.

Raw data:

- [Original Hero Benchmark CSV](benchmarks/hero_benchmark.csv)
- [Studio Benchmark CSV](benchmarks/studio_benchmark.csv)

## 8. Known Artifacts and Solutions

### 8.1 Aliasing

Problem:

A single camera sample per pixel can produce jagged edges
around sphere silhouettes.

Solution:

Use jittered supersampling and average multiple camera rays
inside each pixel.

| Artifact | Improved Result |
| --- | --- |
| ![Aliasing](renders/01_baseline.png) | ![Anti-Aliasing](renders/02_antialiasing.png) |
| 1 camera sample | 16 camera samples |

### 8.2 Stochastic Sampling Noise

Problem:

Using too few area-light samples produces noisy illumination
and grainy shadow boundaries.

Solution:

Increase the number of stratified light samples and average
their lighting contributions.

| Artifact | Improved Result |
| --- | --- |
| ![One Sample](renders/10_noise_1.png) | ![64 Samples](renders/13_noise_64.png) |
| 1 light sample | 64 light samples |

Increasing the sample count reduced measured RMSE by 95.58%.

The improvement comes from additional ray samples rather
than image post-processing.

Full-resolution artifact image:

[Sampling Noise Artifact](renders/10_noise_1.png)

Full-resolution corrected image:

[Reduced Sampling Noise](renders/13_noise_64.png)

### 8.3 Depth-of-Field Sampling Noise

Problem:

Low camera sample counts produce visible grain in
out-of-focus regions.

Solution:

Increase the camera sample count and adjust the aperture
radius and focus distance.

| Earlier Result | Improved Result |
| --- | --- |
| ![Earlier DOF](renders/04_focus_near.png) | ![Improved DOF](renders/17_dof_near_hq.png) |
| 64 camera samples | 256 camera samples |

The improved configuration also uses a smaller aperture
and a focus plane positioned at the center depth of the sphere.

This comparison demonstrates the combined improvement
rather than isolating the effect of sample count alone.

## 9. Benchmark Environment

### Hardware and Software

| Specification | Value |
| --- | --- |
| Computer | MacBook Pro |
| Processor | Apple M5 Pro |
| CPU Cores | 18 |
| Memory | 48 GB |
| Rust Compiler | rustc 1.97.1 |
| Build Configuration | Release |
| Rendering Threads | 1 |
| Triangle Count | 0 |

The renderer uses analytic sphere, plane, and rectangle
intersection calculations instead of triangle meshes.

The original comparison scene contains five spheres
and one ground plane.

The final studio scene contains five spheres, one ground plane,
one backdrop plane, and one emissive rectangle.

Rendering time is measured using `std::time::Instant`.

Image saving time is excluded from the measured rendering time.

### Measurement Configuration Summary

| Experiment | Resolution | Camera Samples per Pixel | Light Samples | Triangles | Threads |
| --- | --- | ---: | ---: | ---: | ---: |
| Noise Comparison | 1280 x 720 | 1 | 1, 4, 16, 64 | 0 | 1 |
| Noise Reference | 1280 x 720 | 1 | 256 | 0 | 1 |
| Depth-of-Field Comparison | 1280 x 720 | 256 | 16 | 0 | 1 |
| Original Hero Before | 1920 x 1080 | 1 | 1 | 0 | 1 |
| Original Hero After | 1920 x 1080 | 256 | 16 | 0 | 1 |
| Studio Before | 2560 x 1440 | 1 | 1 | 0 | 1 |
| Studio Hero | 2560 x 1440 | 256 | 16 | 0 | 1 |

All measurements were collected on the same MacBook Pro
with an Apple M5 Pro processor, 18 CPU cores, and 48 GB
of memory.

The renderer uses one CPU thread and analytic geometry,
which explains the triangle count of zero.

All measurements were performed using the optimized
Rust release build with rustc 1.97.1.

## 10. Project Structure

```text
ray_renderer_final/
├── benchmarks/
│   ├── hardware.txt
│   ├── noise_benchmark.csv
│   ├── depth_of_field.csv
│   ├── hero_benchmark.csv
│   └── studio_benchmark.csv
├── poster/
├── renders/
├── src/
│   ├── camera.rs
│   ├── film.rs
│   ├── light.rs
│   ├── main.rs
│   ├── material.rs
│   ├── plane.rs
│   ├── ray.rs
│   ├── rectangle.rs
│   ├── render.rs
│   ├── sampling.rs
│   ├── scene.rs
│   ├── shading.rs
│   ├── shape.rs
│   ├── sphere.rs
│   └── texture.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
└── README.md
```

### Source File Responsibilities

| File | Responsibility |
| --- | --- |
| `camera.rs` | Pinhole camera, thin-lens camera, and ray generation |
| `film.rs` | Image storage and PNG output |
| `light.rs` | Point lights and rectangular area lights |
| `main.rs` | Scene construction, rendering modes, and benchmarks |
| `material.rs` | Surface colors, shininess, reflection, roughness, and emission |
| `plane.rs` | Ray-plane intersection |
| `ray.rs` | Ray representation and transformations |
| `rectangle.rs` | Finite rectangular geometry |
| `render.rs` | Pixel sampling and rendering |
| `sampling.rs` | Random and distributed sampling |
| `scene.rs` | Scene geometry, lights, and intersection testing |
| `shading.rs` | Lighting, shadows, and recursive reflections |
| `shape.rs` | Common shape interface and intersection information |
| `sphere.rs` | Ray-sphere intersection and texture coordinates |
| `texture.rs` | Image texture loading and sampling retained from the existing renderer |

### Required Rendered Images

| Image | Purpose |
| --- | --- |
| `renders/22_studio_hero.png` | Final hero image |
| `renders/21_studio_before.png` | Before comparison |
| `renders/01_baseline.png` | Baseline and aliasing artifact |
| `renders/02_antialiasing.png` | Anti-aliasing comparison |
| `renders/03_soft_shadows.png` | Soft-shadow demonstration |
| `renders/07_no_reflection.png` | Reflection-disabled comparison |
| `renders/08_mirror_reflection.png` | Mirror reflection demonstration |
| `renders/09_glossy_reflection.png` | Glossy reflection demonstration |
| `renders/10_noise_1.png` | Sampling noise artifact |
| `renders/11_noise_4.png` | Four-light-sample comparison |
| `renders/12_noise_16.png` | Sixteen-light-sample comparison |
| `renders/13_noise_64.png` | Reduced sampling noise |
| `renders/14_noise_comparison.png` | Noise-versus-samples comparison strip |
| `renders/noise_reference_256.png` | High-sample reference image |
| `renders/16_dof_disabled.png` | Depth of field disabled |
| `renders/17_dof_near_hq.png` | Near focus demonstration |
| `renders/18_dof_middle_hq.png` | Middle focus demonstration |
| `renders/19_dof_far_hq.png` | Far focus demonstration |

The individual rendered PNG images are saved at their
original rendering resolutions.

The noise comparison strip uses identical cropped regions
from the four noise experiment images to make the visual
differences easier to compare.

## 11. Testing and Verification

The renderer includes 120 unit tests.

Test results before final repository cleanup:

```text
test result: ok.
120 passed;
0 failed;
0 ignored;
0 measured;
0 filtered out;
finished in 0.02s
```

The tests cover functionality including:

- Ray and geometry intersections.
- Transformation calculations.
- Texture coordinates and texture sampling.
- Anti-aliasing.
- Disk sampling.
- Depth-of-field rendering.
- Reproducible rendering.
- Finite color calculations.

Important tests include:

- `test_antialiasing_edge`
- `test_disk_distribution`
- `test_depth_of_field_render`
- `test_reproducible_render`
- `test_reproducible_depth_of_field`
- `test_render_finite_colors`

The project also passes `cargo check` without errors.

Three unused-code warning groups remain because some
functions from the previous ray tracer implementation
are not used by the final distributed ray tracing scenes.

These functions are retained as part of the existing renderer.

### Reproducibility

The project uses Cargo to manage dependencies and build
the Rust executable.

The rendering modes defined in `src/main.rs` allow each
experiment to be reproduced independently.

The benchmark CSV files record the rendering configurations,
execution times, and measured image error.

Reproducible sampling is verified by the rendering unit tests.

Rendering times may vary depending on the hardware,
compiler version, and system workload.

## 12. Limitations and Future Improvements

The renderer currently uses a single CPU thread.

High-resolution images with large sample counts require
considerable rendering time.

Other limitations include:

- Residual stochastic noise at low sample counts.
- Fixed sample counts rather than adaptive sampling.
- Simplified local lighting and reflection models.
- No acceleration structure for scene intersection testing.
- No interactive graphical interface.
- No full global illumination simulation.

Possible future improvements include:

- Parallel rendering using multiple CPU cores.
- Adaptive sampling based on estimated image variance.
- Importance sampling for glossy reflections.
- Bounding volume hierarchies for larger scenes.
- Motion blur through temporal sampling.
- More physically based material models.

## 13. Academic References

[1] R. L. Cook, T. Porter, and L. Carpenter,
"Distributed Ray Tracing,"
Proceedings of SIGGRAPH '84,
pp. 137-145, 1984.

DOI: https://doi.org/10.1145/800031.808590

[2] R. L. Cook,
"Stochastic Sampling in Computer Graphics,"
ACM Transactions on Graphics,
vol. 5, no. 1, pp. 51-72, 1986.

DOI: https://doi.org/10.1145/7529.8927

[3] M. Pharr, W. Jakob, and G. Humphreys,
Physically Based Rendering: From Theory to Implementation,
4th ed., MIT Press, 2023.

Available: https://pbr-book.org/4ed/

### Connection Between References and Implementation

#### Reference [1] - Distributed Ray Tracing

Cook, Porter, and Carpenter introduce distributed ray
tracing as a method for simulating effects that cannot
be represented accurately using a single ray sample.

This paper provides the theoretical foundation for
the distributed ray tracing techniques in this project.

The related implementations include:

- Rectangular area-light sampling in `src/light.rs`.
- Soft-shadow visibility testing in `src/shading.rs`.
- Thin-lens ray generation in `src/camera.rs`.
- Glossy reflection sampling in `src/shading.rs`.
- Distributed sampling in `src/sampling.rs`.

Project evidence:

- `renders/03_soft_shadows.png`
- `renders/08_mirror_reflection.png`
- `renders/09_glossy_reflection.png`
- `renders/22_studio_hero.png`

#### Reference [2] - Stochastic Sampling in Computer Graphics

Cook discusses stochastic sampling as a method for
reducing structured aliasing artifacts by replacing
them with sampling noise.

This reference provides the theoretical background for
jittered supersampling and the noise-versus-samples
experiment.

The related implementations include:

- Jittered sampling in `src/sampling.rs`.
- Camera sample averaging in `src/render.rs`.
- Noise and RMSE measurements in `src/main.rs`.

The experiment demonstrates that increasing the
number of area-light samples from 1 to 64 reduces
measured RMSE by approximately 95.58%.

Project evidence:

- `renders/01_baseline.png`
- `renders/02_antialiasing.png`
- `renders/14_noise_comparison.png`
- `benchmarks/noise_benchmark.csv`

#### Reference [3] - Physically Based Rendering

Pharr, Jakob, and Humphreys provide technical descriptions
of camera models, sampling algorithms, and light sources.

The relevant sections include:

- Projective Camera Models:
  https://pbr-book.org/4ed/Cameras_and_Film/Projective_Camera_Models

- Stratified Sampler:
  https://pbr-book.org/4ed/Sampling_and_Reconstruction/Stratified_Sampler

- Area Lights:
  https://pbr-book.org/4ed/Light_Sources/Area_Lights

The related implementations include:

- Thin-lens camera in `src/camera.rs`.
- Circular aperture sampling in `src/sampling.rs`.
- Stratified sampling in `src/sampling.rs`.
- Rectangular area-light sampling in `src/light.rs`.

Project evidence:

- `renders/16_dof_disabled.png`
- `renders/17_dof_near_hq.png`
- `renders/18_dof_middle_hq.png`
- `renders/19_dof_far_hq.png`
- `benchmarks/depth_of_field.csv`

These references provide the academic background for the
rendering techniques demonstrated in this project.

The implementations extend the existing course ray tracer.

All benchmark results were measured using this renderer
rather than copied from the academic references.

## 14. Course Materials and Other Resources

This project builds on the ray tracer developed throughout
CS116A: Introduction to Computer Graphics, taught by
Kevin M. Smith.

### Relevant Course Lectures

| Lecture | Concepts Used in This Project | Source Files |
| --- | --- | --- |
| Lecture 2 - Vectors | Vector arithmetic, normalization, dot products, and cross products | `src/ray.rs`, `src/camera.rs`, `src/shading.rs` |
| Lecture 3 - Matrices | Matrix operations and inverse transformations | `src/shape.rs`, `src/sphere.rs`, `src/plane.rs` |
| Lecture 4 - Transformations | Translation, rotation, scaling, and coordinate transformations | `src/main.rs`, `src/ray.rs`, `src/rectangle.rs` |
| Lecture 5 - Camera | Camera coordinate frames and perspective camera construction | `src/camera.rs` |
| Lecture 6 - Intro to Ray Tracing | Primary ray generation, normalized pixel coordinates, nearest-hit rendering, and film storage | `src/camera.rs`, `src/ray.rs`, `src/render.rs`, `src/film.rs` |
| Lecture 7 - Ray-Object Intersections | Parametric rays, ray-sphere intersections, ray-plane intersections, hit records, and valid intersection ranges | `src/sphere.rs`, `src/plane.rs`, `src/rectangle.rs`, `src/shape.rs`, `src/scene.rs` |
| Lecture 8 - Basic Shading | Lambertian diffuse shading, ambient illumination, Blinn-Phong specular shading, and the half vector | `src/shading.rs`, `src/material.rs`, `src/light.rs` |
| Lecture 9 - Shadows and Reflection | Shadow-ray visibility tests, epsilon correction, mirror reflection, and recursive ray tracing | `src/shading.rs`, `src/scene.rs`, `src/material.rs` |
| Lecture 12 - Rendering Meshes | General nearest-hit intersection framework | `src/scene.rs`, `src/shape.rs` |
| Lecture 13 - Texture Mapping I | Nearest-neighbor and bilinear texture sampling retained from the previous assignment | `src/texture.rs` |
| Lecture 14 - Texture Mapping II | Spherical and planar UV mapping retained from the previous assignment | `src/sphere.rs`, `src/plane.rs` |

### Connection Between Lectures and Final Project Extensions

#### Jittered Supersampling

Lecture 6 introduces the basic ray tracing algorithm,
which generates one primary ray per pixel.

The final project extends this algorithm by dividing each
pixel into smaller sampling regions, generating jittered
camera rays, and averaging their colors.

Implementation:

- `src/render.rs`
- `src/sampling.rs`

Academic references: [1], [2], [3].

#### Rectangular Area Lights and Soft Shadows

Lecture 9 introduces shadow rays and visibility testing
for point lights.

The final project extends this technique by generating
shadow rays toward multiple sampled positions on a
rectangular light surface.

Averaging the lighting contributions produces soft shadows
instead of the hard shadows generated by point lights.

Implementation:

- `src/light.rs`
- `src/shading.rs`
- `src/sampling.rs`
- `src/scene.rs`

Academic references: [1], [2], [3].

#### Thin-Lens Camera and Depth of Field

Lectures 5 and 6 introduce the perspective pinhole camera,
camera coordinate frames, and primary ray generation.

The final project extends the pinhole camera by sampling
ray origins across a circular lens aperture and directing
the rays toward a focal point on the focus plane.

The aperture radius and focus distance can be adjusted
to control the depth-of-field effect.

Implementation:

- `src/camera.rs`
- `src/sampling.rs`
- `src/render.rs`

Academic references: [1], [3].

#### Glossy Reflections

Lecture 9 introduces the perfect mirror reflection equation:

$$
R = D - 2(D \cdot N)N
$$

It also introduces recursive reflection rays and a maximum
recursion depth.

The final project extends perfect mirror reflection by
distributing reflection directions around the ideal
reflection direction according to material roughness.

Implementation:

- `src/shading.rs`
- `src/material.rs`
- `src/sampling.rs`

Academic reference: [1].

#### Visible Rectangular Ceiling Light

Lecture 7 introduces the ray-plane intersection equation.

The final project extends the plane intersection technique
by adding finite boundaries to create a rectangular
geometric primitive.

The rectangle is assigned an emissive material and placed
at the same position as the mathematical area light.

Implementation:

- `src/rectangle.rs`
- `src/material.rs`
- `src/main.rs`
- `src/shading.rs`

#### Noise and Performance Analysis

The stochastic sampling techniques described in academic
references [1], [2], and [3] provide the theoretical
background for the noise-versus-samples experiment.

The experiment measures rendering time and RMSE using
1, 4, 16, and 64 area-light samples against a
256-light-sample reference image.

Implementation:

- `src/main.rs`
- `src/light.rs`
- `src/sampling.rs`

Benchmark data:

- `benchmarks/noise_benchmark.csv`

### Geometry and Texture Mapping

The final project uses analytic sphere, plane, and
rectangle intersections rather than triangle meshes.

Lecture 12 discusses the nearest-hit framework, which
also applies to analytic geometric primitives.

The final project does not implement triangle mesh
rendering. Therefore, the triangle count is zero
in all benchmarks.

Texture mapping functionality from Lectures 13 and 14
is retained in the renderer, but external image textures
are not required for the final distributed ray tracing
scenes.

### Supporting Rust Libraries

- glam: https://crates.io/crates/glam
- image: https://crates.io/crates/image
- rand: https://crates.io/crates/rand

The course lectures and library documentation are listed
separately from the three academic references in Section 13.

## 15. Assets and Credits

All scenes in this final project are constructed directly
in Rust using analytic geometric primitives.

The scene geometry, camera configurations, material
properties, and lighting configurations are defined
in `src/main.rs`.

The final studio scene contains:

- Five colored spheres.
- One ground plane.
- One backdrop plane.
- One emissive rectangular ceiling light.

No external 3D models, image textures, environment maps,
or scene files are required to reproduce the final renders.

All submitted rendered images are generated by the
project's Rust ray tracer.

The existing ray tracer builds on the CS116A course
materials taught by Kevin M. Smith.

The academic foundations for the distributed ray tracing
extensions are credited in Section 13.

## 16. Poster and Demonstration Video

Poster:

[View Final Project Poster (PDF)](poster/FinalProjectPoster.pdf)

5-Minute Demonstration video:

[Watch the 5-Minute Demonstration Video](https://youtu.be/IwsxB5qVJj4)

## 17. Conclusion

This project demonstrates how distributed ray tracing improves
the visual quality of a conventional ray tracer.

Jittered supersampling reduces aliasing, rectangular area
lights produce soft shadows, thin-lens sampling produces
depth of field, and distributed reflection directions
produce glossy reflections.

The noise-versus-samples experiment demonstrates that
increasing the number of light samples significantly reduces
image error while increasing computational cost.

Increasing the number of light samples from 1 to 64
reduced RMSE by approximately 95.58%.

The depth-of-field experiment demonstrates that adjusting
the focus distance changes which objects appear sharp
without substantially increasing measured rendering time
when the camera sample count is fixed.

The final studio scene combines all four distributed ray
tracing techniques using five colored spheres, a visible
rectangular ceiling light, and an adjustable focus plane.

The final result demonstrates the visual improvements
and computational trade-offs of distributed ray tracing.
