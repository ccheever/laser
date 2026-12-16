fn main() {
    let special=[-0f32,0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),f32::MAX,f32::MIN,-1.,1.];
    let mut count=0;
    for edge in special {
        for i in (0..11).chain(12..15).chain(24..35) {
            let mut row=[1.;37];
            row[i]=edge;
            let mut sun=Sun::new(Vec3::X,1.).shadows(false);
            sun.direction=Vec3::new(row[0],row[1],row[2]);
            sun.illuminance=row[3];
            sun.colour=row[4..7].try_into().unwrap();
            let mut environment=Environment::day();
            environment.sun_disc=row[7];
            environment.zenith=row[8..11].try_into().unwrap();
            environment.horizon=row[12..15].try_into().unwrap();
            let l=SceneLighting {
                sun, environment, atmosphere:Atmosphere::default(),
                fill:Fill::new(Vec3::X,1.),
                cloud_shadow:CloudShadow{
                    origin_xz:[row[24],row[25]],storm_axis_xz:[row[26],row[27]],
                    coverage:row[28],scale:row[29],speed:row[30],min_transmittance:row[31],
                    storm_split:row[32],cloud_base_m:row[33],tick_hz:row[34],
                }
            };
            row[11]=0.;row[15]=0.;
            let want=lanes(StormSky::from_lighting(&l));
            assert!(k::sky_light(&mut row).unwrap());
            assert_eq!(row.map(f32::to_bits),want.map(f32::to_bits),"lane {i} value {edge}");
            count+=1;
        }
    }
    println!("{count}");
}
