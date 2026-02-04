use crate::assets::model::DisplayTransform;
use glam::{Mat4, Vec3};

pub fn build_mvp_matrix(display: &DisplayTransform, _size: u32) -> Mat4 {
    let scale = display.scale;
    let rotation = display.rotation;
    let translation = display.translation;

    let model = Mat4::from_translation(Vec3::new(-8.0, -8.0, -8.0));

    let rot_x = Mat4::from_rotation_x((-rotation[0]).to_radians());
    let rot_y = Mat4::from_rotation_y(rotation[1].to_radians());
    let rot_z = Mat4::from_rotation_z(rotation[2].to_radians());
    let rotation_mat = rot_x * rot_y * rot_z;

    let scale_mat = Mat4::from_scale(Vec3::new(scale[0], scale[1], scale[2]));

    let translate_mat = Mat4::from_translation(Vec3::new(
        translation[0],
        translation[1],
        translation[2],
    ));

    let view = translate_mat * scale_mat * rotation_mat;

    let ortho_scale = 10.0;
    let projection = Mat4::orthographic_rh(
        -ortho_scale,
        ortho_scale,
        -ortho_scale,
        ortho_scale,
        -100.0,
        100.0,
    );

    projection * view * model
}
