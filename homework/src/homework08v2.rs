use dataio::dataio::{FileDataType, publish_matlab_script, write_data_to_file};
use rand::rngs::ThreadRng;
use std::{f64::consts::PI, time::Instant};

const PATHS: [&str; 31] = [
    "output\\output_hw08\\p1_space.json",
    "output\\output_hw08\\p1_dt06_time.json",
    "output\\output_hw08\\p1_dt06_wave00.json",
    "output\\output_hw08\\p1_dt06_wave05.json",
    "output\\output_hw08\\p1_dt06_wave10.json",
    "output\\output_hw08\\p1_dt06_wave15.json",
    "output\\output_hw08\\p1_dt06_wave20.json",
    "output\\output_hw08\\p1_dt06_energy.json",
    "output\\output_hw08\\p1_dt10_time.json",
    "output\\output_hw08\\p1_dt10_wave00.json",
    "output\\output_hw08\\p1_dt10_wave05.json",
    "output\\output_hw08\\p1_dt10_wave10.json",
    "output\\output_hw08\\p1_dt10_wave15.json",
    "output\\output_hw08\\p1_dt10_wave20.json",
    "output\\output_hw08\\p1_dt10_energy.json",
    "output\\output_hw08\\p1_dt14_time.json",
    "output\\output_hw08\\p1_dt14_wave00.json",
    "output\\output_hw08\\p1_dt14_wave05.json",
    "output\\output_hw08\\p1_dt14_wave10.json",
    "output\\output_hw08\\p1_dt14_wave15.json",
    "output\\output_hw08\\p1_dt14_wave20.json",
    "output\\output_hw08\\p1_dt14_energy.json",
    "output\\output_hw08\\p2_space.json",
    "output\\output_hw08\\p2_time.json",
    "output\\output_hw08\\p2_diffusion00.json",
    "output\\output_hw08\\p2_diffusion15.json",
    "output\\output_hw08\\p2_diffusion30.json",
    "output\\output_hw08\\p2_diffusion45.json",
    "output\\output_hw08\\p2_diffusion60.json",
    "output\\output_hw08\\p2_peaksim.json",
    "output\\output_hw08\\p2_peakext.json",
];

pub fn homework08v2(_rng: &mut ThreadRng) -> () {
    let hw08_start = Instant::now();
    println!("Homework 08v2 start!");

    let run_hw08problem1 = true;
    let run_hw08problem2 = true;
    let run_hw08problem3 = false;
    let run_hw08matlab = true;

    if run_hw08problem1 {
        hw08_problem1();
    }
    if run_hw08problem2 {
        hw08_problem2();
    }
    if run_hw08problem3 {
        hw08_problem3();
    }
    if run_hw08matlab {
        publish_matlab_script(
            "scripts\\matlab_hw08v2.m",
            "matlab_hw08v2",
            "output\\output_hw08\\hw08v2_document.pdf",
            PATHS.to_vec(),
        );
    }

    let hw08_duration = hw08_start.elapsed();
    println!("Homework 08v2 finish! Time elapsed: {:?}", hw08_duration);
}

fn hw08_problem1() -> () {
    let hw8q1_start = Instant::now();
    println!("Hw 08v2 problem 1 start!");

    let v = 1.0;
    let dx = 0.1f64;
    let minx = -20.0;
    let maxx = 50.0;
    let maxt = 20.0f64;
    let w = 5.0;

    let u0_x = |x: f64| {
        ({
            let a = x / w;
            -a * a
        })
        .exp()
    };

    let numx = ((maxx - minx) / dx).ceil() as usize;
    let x_j = (0..=numx).map(|j| minx + (j as f64) * dx).collect();
    write_data_to_file::<Vec<f64>>(&x_j, PATHS[0], FileDataType::Json);

    let tplot = [0.0f64, 5.0, 10.0, 15.0, 20.0];

    let mut c = 1;
    for dt in [0.06, 0.10, 0.14] {
        let numt = (maxt / dt).ceil() as usize;
        let nplot = tplot.map(|t| (t / dt).round() as usize);
        let t_n = (0..=numt).map(|n| (n as f64) * dt).collect();

        let km = (1.0 + v * dt / dx) / 2.0;
        let kp = (1.0 - v * dt / dx) / 2.0;

        write_data_to_file::<Vec<f64>>(&t_n, PATHS[c], FileDataType::Json);
        c += 1;

        let e_n = t_n
            .iter()
            .enumerate()
            .scan(
                x_j.iter().map(|&xj| u0_x(xj)).collect::<Vec<f64>>(),
                |un_j, (n, _)| {
                    if n != 0 {
                        let maxj = un_j.len() - 1;
                        *un_j = un_j
                            .iter()
                            .enumerate()
                            .map(|(j, _)| {
                                let (jm1, jp1) = match j {
                                    0 => (maxj - 1, 1),
                                    j if j == maxj => (j - 1, 0),
                                    j => (j - 1, j + 1),
                                };
                                let (unjm1, unjp1) = (un_j[jm1], un_j[jp1]);
                                km * unjm1 + kp * unjp1
                            })
                            .collect();
                    }
                    if nplot.contains(&n) {
                        write_data_to_file::<Vec<f64>>(&un_j, PATHS[c], FileDataType::Json);
                        c += 1;
                    }
                    Some(dx * un_j.iter().skip(1).map(|&unj| unj * unj).sum::<f64>())
                },
            )
            .collect();
        write_data_to_file::<Vec<f64>>(&e_n, PATHS[c], FileDataType::Json);
        c += 1;
    }

    let hw8q1_duration = hw8q1_start.elapsed();
    println!(
        "Hw 08v2 problem 1 finish! Time elapsed: {:?}",
        hw8q1_duration
    );
}

fn hw08_problem2() -> () {
    let hw8q2_start = Instant::now();
    println!("Hw 08v2 problem 2 start!");

    let dee = 0.5;
    let w = 10.0;

    let dx = 0.1f64;
    let minx = -60.0;
    let maxx = 60.0;
    let numx = ((maxx - minx) / dx).ceil() as usize;
    let x_j = (0..=numx).map(|j| minx + (j as f64) * dx).collect();
    write_data_to_file::<Vec<f64>>(&x_j, PATHS[22], FileDataType::Json);
    let maxj = x_j.len() - 1;

    let dt = 1.0f64;
    let maxt = 60.0;
    let numt = (maxt / dt).ceil() as usize;
    let t_n = (0..=numt).map(|n| (n as f64) * dt).collect();
    write_data_to_file::<Vec<f64>>(&t_n, PATHS[23], FileDataType::Json);

    let u0_j = x_j
        .iter()
        .enumerate()
        .map(|(j, &xj)| match j {
            0 => 0.0,
            j if j == maxj => 0.0,
            _ => {
                let a = xj / w;
                (-a * a).exp()
            }
        })
        .collect::<Vec<f64>>();
    let r = dee * dt / (dx * dx);

    let nplot = [0.0, 15.0, 30.0, 45.0, 60.0].map(|t| t_n.iter().position(|&tn| tn == t).unwrap());
    let jplot = x_j.iter().position(|&xn| xn == 0.0).unwrap();
    let (k1, k2, k3) = (r / 2.0, 1.0 - r, r / 2.0);

    let (a, b, c) = (-r / 2.0, 1.0 + r, -r / 2.0);
    let (chat_j, q_j) = x_j
        .iter()
        .enumerate()
        .scan(0.0, |chat, (j, _)| {
            let q;
            match j {
                0 => {
                    q = 0.0;
                    *chat = 0.0;
                }
                j if j == maxj => {
                    q = 0.0;
                    *chat = 0.0;
                }
                1 => {
                    q = b;
                    *chat = c / b;
                }
                _ => {
                    q = b - a * *chat;
                    *chat = c / q;
                }
            };
            Some((*chat, q))
        })
        .unzip::<f64, f64, Vec<f64>, Vec<f64>>();

    let mut i = 24;
    let peak_sim = t_n
        .iter()
        .enumerate()
        .scan(u0_j, |un_j, (n, _)| {
            if n != 0 {
                let d_j = un_j.iter().enumerate().map(|(j, &unj)| {
                    let (jm1, jp1) = match j {
                        0 => (0, 1),
                        j if j == maxj => (j - 1, j),
                        j => (j - 1, j + 1),
                    };
                    let (unjm1, unjp1) = (un_j[jm1], un_j[jp1]);
                    k1 * unjm1 + k2 * unj + k3 * unjp1
                });
                let dhat_j = d_j
                    .enumerate()
                    .scan(0.0, |dhatj, (j, dj)| {
                        *dhatj = match j {
                            0 => 0.0,
                            j if j == maxj => 0.0,
                            1 => dj / b,
                            j => (dj - a * *dhatj) / q_j[j],
                        };
                        Some(*dhatj)
                    })
                    .collect::<Vec<f64>>();
                *un_j = dhat_j
                    .into_iter()
                    .enumerate()
                    .rev()
                    .scan(0.0, |unj, (j, dhatj)| {
                        *unj = match j {
                            0 => 0.0,
                            j if j == maxj => 0.0,
                            j if j == maxj - 1 => dhatj,
                            j => dhatj - chat_j[j] * *unj,
                        };
                        Some(*unj)
                    })
                    .collect::<Vec<f64>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<f64>>();
            }
            if nplot.contains(&n) {
                write_data_to_file::<Vec<f64>>(&un_j, PATHS[i], FileDataType::Json);
                i += 1;
            }
            Some(un_j[jplot])
        })
        .collect();
    write_data_to_file::<Vec<f64>>(&peak_sim, PATHS[29], FileDataType::Json);

    let peak_exact = t_n
        .iter()
        .map(|&t| 1.0 / (1.0 + 4.0 * dee * t / (w * w)).sqrt())
        .collect();
    write_data_to_file::<Vec<f64>>(&peak_exact, PATHS[30], FileDataType::Json);

    let hw8q2_duration = hw8q2_start.elapsed();
    println!(
        "Hw 08v2 problem 2 finish! Time elapsed: {:?}",
        hw8q2_duration
    );
}

fn hw08_problem3() -> () {
    let hw8q3_start = Instant::now();
    println!("Hw 08v2 problem 3 start!");

    let del = 0.022;

    let n = 256;
    let minx = 0.0;
    let maxx = 2.0;
    let dx = 2.0 / (n as f64);
    let numx = ((maxx - minx) / dx).ceil() as usize;
    let x_j = (0..=numx).map(|j| minx + (j as f64) * dx).collect();
    write_data_to_file::<Vec<f64>>(&x_j, PATHS[31], FileDataType::Json);

    let tb = 1.0 / PI;
    let maxt = 6.0 * tb;
    let dt = 0.0001;
    let numt = (maxt / dt).ceil() as usize;
    let t_n = (0..=numt).map(|n| (n as f64) * dt).collect();
    write_data_to_file::<Vec<f64>>(&t_n, PATHS[32], FileDataType::Json);

    let u0_x = x_j.iter().map(|&x| (PI * x).cos()).collect::<Vec<f64>>();

    // write_data_to_file::<Vec<Vec<f64>>>(&u_n_j, PATHS[33], FileDataType::Json);

    let hw8q3_duration = hw8q3_start.elapsed();
    println!(
        "Hw 08v2 problem 3 finish! Time elapsed: {:?}",
        hw8q3_duration
    );
}
