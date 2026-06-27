import re

with open('src/world.rs', 'r') as f:
    content = f.read()

target = """                    MobSpawnType::Zombie => {
                        e.insert((
                            Zombie,
                            PbrBundle {
                                mesh: meshes.add(Cuboid::new(0.6, 1.8, 0.6)),
                                material: materials.add(Color::srgb(0.1, 0.5, 0.1)),
                                transform: Transform::from_translation(pos),
                                ..default()
                            }
                        ));
                    }
                    MobSpawnType::Pig => {
                        e.insert((
                            Pig,
                            PbrBundle {
                                mesh: meshes.add(Cuboid::new(0.8, 0.8, 1.2)),
                                material: materials.add(Color::srgb(0.9, 0.5, 0.5)),
                                transform: Transform::from_translation(pos),
                                ..default()
                            }
                        ));
                    }
                    MobSpawnType::IronGolem => {
                        e.insert((
                            IronGolem,
                            PbrBundle {
                                mesh: meshes.add(Cuboid::new(1.4, 2.5, 1.0)),
                                material: materials.add(Color::srgb(0.8, 0.8, 0.8)),
                                transform: Transform::from_translation(pos),
                                ..default()
                            }
                        ));
                    }
                    MobSpawnType::Villager => {
                        e.insert((
                            Villager,
                            PbrBundle {
                                mesh: meshes.add(Cuboid::new(0.6, 1.8, 0.6)),
                                material: materials.add(Color::srgb(0.6, 0.4, 0.2)),
                                transform: Transform::from_translation(pos),
                                ..default()
                            }
                        ));
                    }
                    MobSpawnType::Creeper => {
                        e.insert((
                            Creeper { explode_timer: 0.0 },
                            PbrBundle {
                                mesh: meshes.add(Cuboid::new(0.6, 1.8, 0.6)),
                                material: materials.add(Color::srgb(0.2, 0.8, 0.2)),
                                transform: Transform::from_translation(pos),
                                ..default()
                            }
                        ));
                    }"""

replacement = """                    MobSpawnType::Zombie => {
                        e.insert((
                            Zombie,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.1, 0.5, 0.1));
                            let cloth = materials.add(Color::srgb(0.2, 0.2, 0.8));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.6, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.8, 0.3)), material: cloth.clone(), transform: Transform::from_xyz(0.0, 0.9, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.4, 0.9, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.4, 0.9, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(-0.15, 0.35, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(0.15, 0.35, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Pig => {
                        e.insert((
                            Pig,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.9, 0.5, 0.5));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.5, 1.0)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.5, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.4, 0.4)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.7, 0.6), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.15, 0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.15, 0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.15, -0.4), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.15, 0.3, 0.15)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.15, -0.4), ..default() });
                        });
                    }
                    MobSpawnType::IronGolem => {
                        e.insert((
                            IronGolem,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.8, 0.8, 0.8));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.6, 0.6)), material: mat.clone(), transform: Transform::from_xyz(0.0, 2.3, -0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(1.2, 1.2, 0.7)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.4, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.3, 1.8, 0.3)), material: mat.clone(), transform: Transform::from_xyz(-0.75, 1.1, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.3, 1.8, 0.3)), material: mat.clone(), transform: Transform::from_xyz(0.75, 1.1, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.4)), material: mat.clone(), transform: Transform::from_xyz(-0.25, 0.4, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.4)), material: mat.clone(), transform: Transform::from_xyz(0.25, 0.4, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Villager => {
                        e.insert((
                            Villager,
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let skin = materials.add(Color::srgb(0.8, 0.6, 0.4));
                            let cloth = materials.add(Color::srgb(0.4, 0.3, 0.2));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: skin.clone(), transform: Transform::from_xyz(0.0, 1.7, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.1, 0.2, 0.1)), material: skin.clone(), transform: Transform::from_xyz(0.0, 1.55, 0.25), ..default() }); // Nose
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.9, 0.4)), material: cloth.clone(), transform: Transform::from_xyz(0.0, 0.95, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.6, 0.3, 0.3)), material: skin.clone(), transform: Transform::from_xyz(0.0, 0.9, 0.2), ..default() }); // Folded arms
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(-0.15, 0.35, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.25, 0.7, 0.25)), material: cloth.clone(), transform: Transform::from_xyz(0.15, 0.35, 0.0), ..default() });
                        });
                    }
                    MobSpawnType::Creeper => {
                        e.insert((
                            Creeper { explode_timer: 0.0 },
                            SpatialBundle::from_transform(Transform::from_translation(pos)),
                        )).with_children(|parent| {
                            let mat = materials.add(Color::srgb(0.2, 0.8, 0.2));
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)), material: mat.clone(), transform: Transform::from_xyz(0.0, 1.45, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.4, 0.8, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.0, 0.8, 0.0), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.2, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.2, 0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(-0.2, 0.2, -0.2), ..default() });
                            parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.2, 0.4, 0.2)), material: mat.clone(), transform: Transform::from_xyz(0.2, 0.2, -0.2), ..default() });
                        });
                    }"""

if target in content:
    with open('src/world.rs', 'w') as f:
        f.write(content.replace(target, replacement))
    print("Patched successfully")
else:
    print("Could not find target block")

