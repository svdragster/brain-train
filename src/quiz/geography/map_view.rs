use super::world_data::WORLD_DATA;
use earcutr::earcut;
use gpui::*;

/// Colors for the map (pastel palette)
const OCEAN_COLOR: u32 = 0xa8d5e5;    // Soft pastel blue
const LAND_COLOR: u32 = 0xb8e0c8;     // Soft pastel green
const HIGHLIGHT_COLOR: u32 = 0xffb3b3; // Soft pastel coral/red
const BORDER_COLOR: u32 = 0x8a9a8a;   // Muted gray-green
const BORDER_WIDTH: f32 = 1.0;

/// Rendering parameters passed from prepaint to paint
struct MapRenderParams {
    bounds: Bounds<Pixels>,
    zoom: f32,
    center_lon: f32,
    center_lat: f32,
    target_country: Option<String>,
}

/// Convert latitude to Mercator Y for zoom calculations
fn lat_to_mercator(lat: f64) -> f64 {
    let lat_rad = lat.clamp(-85.0, 85.0).to_radians();
    (std::f64::consts::FRAC_PI_4 + lat_rad / 2.0).tan().ln()
}

/// Render the world map as a canvas element
pub fn render_map(target_country: Option<&str>) -> impl IntoElement {
    let target = target_country.map(|s| s.to_string());

    // Calculate zoom and center based on target country
    let (zoom, center_lon, center_lat) = if let Some(ref code) = target {
        if let Some(country) = WORLD_DATA.countries.get(code) {
            let bounds = &country.bounds;

            // Calculate zoom using Mercator-projected bounds
            let merc_min_y = lat_to_mercator(bounds.min_lat);
            let merc_max_y = lat_to_mercator(bounds.max_lat);
            let merc_height = (merc_max_y - merc_min_y).abs();
            let width_rad = bounds.width().to_radians();

            // Use the larger dimension to determine zoom
            let max_dim = width_rad.max(merc_height) as f32;

            // Zoom so country takes about 1/4 of the view (π/2 radians at zoom=1)
            let zoom = (std::f32::consts::FRAC_PI_2 / max_dim).min(12.0).max(1.5);

            (zoom, country.centroid.lon as f32, country.centroid.lat as f32)
        } else {
            (1.0, 0.0, 20.0)
        }
    } else {
        (1.0, 0.0, 20.0) // Default: show whole world, slightly north of equator
    };

    canvas(
        move |bounds, _window, _cx| MapRenderParams {
            bounds,
            zoom,
            center_lon,
            center_lat,
            target_country: target.clone(),
        },
        move |_bounds, params, window, _cx| {
            paint_map(window, &params);
        },
    )
    .size_full()
    .bg(rgb(OCEAN_COLOR))
}

/// Paint the map with all countries
fn paint_map(window: &mut Window, params: &MapRenderParams) {
    let bounds = params.bounds;
    let world = &*WORLD_DATA;

    // First pass: Draw filled countries using proper triangulation
    for (code, country) in &world.countries {
        let is_highlighted = params
            .target_country
            .as_ref()
            .map(|t| t == code)
            .unwrap_or(false);

        let fill_color = if is_highlighted {
            rgb(HIGHLIGHT_COLOR)
        } else {
            rgb(LAND_COLOR)
        };

        // Draw each polygon of the country
        for polygon in &country.polygons {
            if polygon.exterior.len() < 3 {
                continue;
            }

            // Convert to screen coordinates
            let screen_points: Vec<Point<Pixels>> = polygon
                .exterior
                .iter()
                .map(|&(lon, lat)| {
                    geo_to_screen(
                        lon as f32,
                        lat as f32,
                        bounds,
                        params.zoom,
                        params.center_lon,
                        params.center_lat,
                    )
                })
                .collect();

            // Use proper triangulation to fill the polygon
            paint_polygon(window, &screen_points, fill_color);
        }
    }

    // Second pass: Draw borders
    let border_color = rgb(BORDER_COLOR);
    for (_code, country) in &world.countries {
        for polygon in &country.polygons {
            if polygon.exterior.len() < 2 {
                continue;
            }

            // Convert all points to screen coordinates
            let screen_points: Vec<Point<Pixels>> = polygon
                .exterior
                .iter()
                .map(|&(lon, lat)| {
                    geo_to_screen(
                        lon as f32,
                        lat as f32,
                        bounds,
                        params.zoom,
                        params.center_lon,
                        params.center_lat,
                    )
                })
                .collect();

            // Draw border segments
            for i in 0..screen_points.len() {
                let p1 = screen_points[i];
                let p2 = screen_points[(i + 1) % screen_points.len()];
                draw_line(window, p1, p2, BORDER_WIDTH, border_color);
            }
        }
    }
}

/// Draw a line between two points as a thin quad
fn draw_line(window: &mut Window, p1: Point<Pixels>, p2: Point<Pixels>, width: f32, color: impl Into<Hsla>) {
    let color: Hsla = color.into();
    let x1: f32 = p1.x.into();
    let y1: f32 = p1.y.into();
    let x2: f32 = p2.x.into();
    let y2: f32 = p2.y.into();

    // Calculate perpendicular offset for line width
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();

    if len < 0.001 {
        return;
    }

    let half_width = width / 2.0;
    let nx = -dy / len * half_width;
    let ny = dx / len * half_width;

    // Create a thin quad (4 corners of the line)
    let mut path = Path::new(point(px(x1 + nx), px(y1 + ny)));
    path.line_to(point(px(x2 + nx), px(y2 + ny)));
    path.line_to(point(px(x2 - nx), px(y2 - ny)));
    path.line_to(point(px(x1 - nx), px(y1 - ny)));

    window.paint_path(path, color);
}

/// Paint a polygon using proper ear-clipping triangulation for concave shapes
fn paint_polygon(window: &mut Window, screen_points: &[Point<Pixels>], color: impl Into<Hsla>) {
    if screen_points.len() < 3 {
        return;
    }

    // Flatten points for earcutr: [x0, y0, x1, y1, ...]
    let coords: Vec<f64> = screen_points
        .iter()
        .flat_map(|p| {
            let x: f32 = p.x.into();
            let y: f32 = p.y.into();
            [x as f64, y as f64]
        })
        .collect();

    // Triangulate using ear-clipping algorithm
    let triangles = match earcut(&coords, &[], 2) {
        Ok(t) => t,
        Err(_) => return,
    };

    // Draw each triangle
    let color: Hsla = color.into();
    for tri in triangles.chunks(3) {
        if tri.len() == 3 {
            let p0 = screen_points[tri[0]];
            let p1 = screen_points[tri[1]];
            let p2 = screen_points[tri[2]];

            let mut path = Path::new(p0);
            path.line_to(p1);
            path.line_to(p2);
            window.paint_path(path, color);
        }
    }
}

/// Convert latitude to Mercator Y coordinate
fn lat_to_mercator_y(lat: f32) -> f32 {
    // Clamp latitude to avoid infinity at poles
    let lat_rad = lat.clamp(-85.0, 85.0).to_radians();
    // Mercator projection: y = ln(tan(π/4 + lat/2))
    (std::f32::consts::FRAC_PI_4 + lat_rad / 2.0).tan().ln()
}

/// Convert geographic coordinates (lon, lat) to screen pixels using Web Mercator projection
fn geo_to_screen(
    lon: f32,
    lat: f32,
    bounds: Bounds<Pixels>,
    zoom: f32,
    center_lon: f32,
    center_lat: f32,
) -> Point<Pixels> {
    // Convert to Mercator coordinates
    let x = lon.to_radians();
    let y = lat_to_mercator_y(lat);

    let center_x = center_lon.to_radians();
    let center_y = lat_to_mercator_y(center_lat);

    // Offset from center
    let dx = x - center_x;
    let dy = center_y - y; // Flip Y axis (Mercator Y increases upward, screen Y increases downward)

    // Scale to screen - convert Pixels to f32
    let screen_width: f32 = bounds.size.width.into();
    let screen_height: f32 = bounds.size.height.into();
    let origin_x: f32 = bounds.origin.x.into();
    let origin_y: f32 = bounds.origin.y.into();

    // Base scale: fit world (-π to π) to screen width at zoom=1
    let base_scale = screen_width.min(screen_height) / (2.0 * std::f32::consts::PI);

    // Apply zoom
    let screen_x = origin_x + screen_width / 2.0 + dx * zoom * base_scale;
    let screen_y = origin_y + screen_height / 2.0 + dy * zoom * base_scale;

    point(px(screen_x), px(screen_y))
}
