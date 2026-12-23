use godot::{
    classes::{
        INode3D, MultiMesh, MultiMeshInstance3D, Node, SphereMesh, StandardMaterial3D,
        base_material_3d::Feature, multi_mesh::TransformFormat,
    },
    obj::{Gd, NewAlloc, NewGd, WithBaseField},
    prelude::{
        Array, Base, Color, GodotClass, Node3D, Transform3D, Vector3, godot_api, godot_print,
    },
};
use std::f32::consts;

// The number of points computed for the torus knot.
const POINT_COUNT: usize = 10_000;
// The diameter of each spherical point in the torus knot.
const POINT_DIAMETER: f32 = 0.05;

// ===== Definitions ===========================================================

/// Definition of our [`TorusKnot`] struct, which inherits from [`Node3D`].
#[derive(GodotClass)]
#[class(base=Node3D, tool)]
struct TorusKnot {
    /// The base [`Node3D`] of our class that the [`TorusKnot`] is built upon.
    #[base]
    base: Base<Node3D>,

    /// Parameter `p` of the torus knot.
    /// Represents the number of times the knot winds around the torus's axis of rotational symmetry.
    p: i32,

    /// Parameter `q` of the torus knot.
    /// Represents the number of times the knot winds around the interior axis of the torus.
    q: i32,

    pub points: Array<Vector3>,
}

// ===== Implementations =======================================================

/// Implementation of our [`TorusKnot`] struct, which inherits from [`Node3D`].
#[godot_api]
impl INode3D for TorusKnot {
    /// Called when the [`TorusKnot`] node is created.
    ///
    /// # Parameters:
    /// - `base`: The base [`Node3D`] of our class that the [`TorusKnot`] is built upon.
    ///
    /// # Returns:
    /// A new instance of the [`TorusKnot`] struct.
    fn init(base: Base<Node3D>) -> Self {
        godot_print!("TorusKnot created!");

        Self {
            base: base,
            p: 4,
            q: 5,
            points: Array::new(),
        }
    }

    /// Called when the [`TorusKnot`] node enters the scene tree.
    ///
    /// # Parameters:
    /// - `self`: A mutable reference to the current instance of the [`TorusKnot`] struct.
    fn ready(&mut self) {
        self.clear_existing_points();
        self.compute_point_positions();
        self.render_points();
    }
}

/// Implementation of our [`TorusKnot`] struct.
impl TorusKnot {
    /// Clears all existing child nodes of the [`TorusKnot`] node.
    ///
    /// # Parameters:
    /// - `self`: A mutable reference to the current instance of the [`TorusKnot`] struct.
    fn clear_existing_points(&mut self) {
        let child_nodes: Array<Gd<Node>> = self.base().get_children();

        // Iterate through all child nodes and free their memory
        for child in child_nodes.iter_shared() {
            self.base_mut().remove_child(&child);
            child.free(); // Free the child node to prevent memory leaks
        }

        // Clear the points array to remove any existing point data
        self.points.clear();
    }

    /// Computes the positions of the points that form the torus knot and stores them in the `points` array.
    /// Points are distributed along the torus knot based on `POINT_COUNT`.
    ///
    /// # Parameters:
    /// - `self`: A mutable reference to the current instance of the [`TorusKnot`] struct.
    fn compute_point_positions(&mut self) {
        // Calculate the change in angle based on `POINT_COUNT`
        let delta: f32 = (2.0 * consts::PI) / (POINT_COUNT as f32);

        for i in 0..POINT_COUNT {
            let i: f32 = i as f32;
            let p: f32 = self.p as f32;
            let q: f32 = self.q as f32;

            let phi: f32 = i * delta;
            let r: f32 = (q * phi).cos();

            let x: f32 = r * (p * phi).cos();
            let y: f32 = r * (p * phi).sin();
            let z: f32 = -(q * phi).sin();

            self.points.push(Vector3::new(x, y, z));
        }
    }

    /// Renders the points of the torus knot in the scene using a `MultiMeshInstance3D` for efficient rendering.
    ///
    /// Each point is represented as a small sphere, and the positions of the spheres are set based on the computed points in the `points` array.
    ///
    /// # Parameters:
    /// - `self`: A mutable reference to the current instance of the [`TorusKnot`] struct.
    fn render_points(&mut self) {
        // Create a `MultiMeshInstance3D` node to efficiently render all points
        let mut multi_mesh_instance_3d: Gd<MultiMeshInstance3D> = MultiMeshInstance3D::new_alloc();

        // Create a `MultiMesh` to hold the geometry of the points
        let mut multi_mesh: Gd<MultiMesh> = MultiMesh::new_gd();
        multi_mesh.set_transform_format(TransformFormat::TRANSFORM_3D);
        multi_mesh.set_instance_count(self.points.len() as i32);

        // Create a `SphereMesh` for each object
        let mut sphere_mesh: Gd<SphereMesh> = SphereMesh::new_gd();
        sphere_mesh.set_radius(POINT_DIAMETER / 2.0);
        sphere_mesh.set_height(POINT_DIAMETER);

        // Create a `StandardMaterial3D` for the spheres
        let mut standard_material_3d: Gd<StandardMaterial3D> = StandardMaterial3D::new_gd();
        standard_material_3d.set_albedo(Color::BLACK);
        standard_material_3d.set_feature(Feature::EMISSION, true);
        standard_material_3d.set_emission(Color::from_rgb(1.0, 0.0, 0.0));
        standard_material_3d.set_emission_energy_multiplier(1.0);

        // Set properties for each instance in the `MultiMesh` iteratively
        for (i, point) in self.points.iter_shared().enumerate() {
            let transform: Transform3D = Transform3D::new(
                // Use the identity basis (no rotation)
                Transform3D::IDENTITY.basis,
                // Set the origin to the point's position
                point,
            );
            multi_mesh.set_instance_transform(i as i32, transform);
        }

        // Set the material for the `SphereMesh` to the `StandardMaterial3D`
        sphere_mesh.set_material(Some(&standard_material_3d));
        // Set the `MultiMesh` to use the `SphereMesh` as its geometry
        multi_mesh.set_mesh(Some(&sphere_mesh));
        // Set the `MultiMeshInstance3D` to use the `MultiMesh`
        multi_mesh_instance_3d.set_multimesh(Some(&multi_mesh));
        // Add the `MultiMeshInstance3D` as a child of the current node to render it in the scene
        self.base_mut().add_child(&multi_mesh_instance_3d);
    }
}
