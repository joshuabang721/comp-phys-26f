use dataio::dataio::{
    FileDataType, publish_matlab_script, read_data_from_file, write_data_to_file,
};
use rand::{RngExt, rngs::ThreadRng};
use std::{f64::consts::PI, time::Instant};

const PATHS: [&str; 28] = [
    "output\\output_hw10\\pidx.json",
    "output\\output_hw10\\p08_covmat_cij.json",
    "output\\output_hw10\\p08_eigval_la.json",
    "output\\output_hw10\\p08_eigvec_uia.json",
    "output\\output_hw10\\p08_letcord_z1n.json",
    "output\\output_hw10\\p08_letcord_z2n.json",
    "output\\output_hw10\\p08_retvar_f2.json",
    "output\\output_hw10\\p30_covmat_cij.json",
    "output\\output_hw10\\p30_eigval_la.json",
    "output\\output_hw10\\p30_eigvec_uia.json",
    "output\\output_hw10\\p30_letcord_z1n.json",
    "output\\output_hw10\\p30_letcord_z2n.json",
    "output\\output_hw10\\p30_retvar_f2.json",
    "output\\output_hw10\\p50_covmat_cij.json",
    "output\\output_hw10\\p50_eigval_la.json",
    "output\\output_hw10\\p50_eigvec_uia.json",
    "output\\output_hw10\\p50_letcord_z1n.json",
    "output\\output_hw10\\p50_letcord_z2n.json",
    "output\\output_hw10\\p50_retvar_f2.json",
    "output\\output_hw10\\p08_data_sbari.json",
    "output\\output_hw10\\p08_data_xni.json",
    "output\\output_hw10\\p2_config0_orig.json",
    "output\\output_hw10\\p2_config1_orig.json",
    "output\\output_hw10\\p2_config0_rec.json",
    "output\\output_hw10\\p2_config1_rec.json",
    "output\\output_hw10\\p2_z1.json",
    "output\\output_hw10\\p2_z2.json",
    "output\\output_hw10\\p2_loss.json",
];

pub fn homework10(rng: &mut ThreadRng) -> () {
    let hw10_start = Instant::now();
    println!("Homework 10 start!");

    let run_hw10problem1 = false;
    let run_hw10problem2 = false;
    let run_hw10problem3 = false;
    let run_hw10matlab = true;

    if run_hw10problem1 {
        hw10_problem1(rng);
    }
    if run_hw10problem2 {
        hw10_problem2(rng);
    }
    if run_hw10problem3 {
        hw10_problem3();
    }
    if run_hw10matlab {
        publish_matlab_script(
            "scripts\\matlab_hw10.m",
            "matlab_hw10",
            "output\\output_hw10\\hw10_document.pdf",
            PATHS.to_vec(),
        );
    }

    let hw10_duration = hw10_start.elapsed();
    println!("Homework 10 finish! Time elapsed: {:?}", hw10_duration);
}

fn hw10_problem1(rng: &mut ThreadRng) -> () {
    let hw10q1_start = Instant::now();
    println!("Hw 10 question 1 start!");

    let periodic = [1, 1, -1, -1];
    let num_m = 600;
    let num_n = 32;

    let prob = [0.08, 0.30, 0.50];

    for (pidx, &p) in prob.iter().enumerate() {
        write_data_to_file(&pidx, PATHS[0], FileDataType::Json);

        let x_n_i = {
            let s_n_i = (0..num_m)
                .map(|_| {
                    periodic
                        .into_iter()
                        .cycle()
                        .skip(rng.random_range(0..4))
                        .take(num_n)
                        .map(|sni| if rng.random_bool(p) { -sni } else { sni })
                        .collect()
                })
                .collect::<Vec<Vec<i32>>>();

            let sbar_i = (0..num_n)
                .map(|i| (0..num_m).map(|n| s_n_i[n][i] as f64).sum::<f64>() / (num_m as f64))
                .collect::<Vec<f64>>();

            if pidx == 0 {
                write_data_to_file(&sbar_i, PATHS[19], FileDataType::Json);
            }

            s_n_i
                .into_iter()
                .map(|sn_i| {
                    sn_i.into_iter()
                        .enumerate()
                        .map(|(i, sni)| (sni as f64) - sbar_i[i])
                        .collect()
                })
                .collect::<Vec<Vec<f64>>>()
        };

        if pidx == 0 {
            write_data_to_file(&x_n_i, PATHS[20], FileDataType::Json);
        }

        let c_i_j = (0..num_n)
            .map(|i| {
                (0..num_n)
                    .map(|j| {
                        (0..num_m).map(|n| x_n_i[n][i] * x_n_i[n][j]).sum::<f64>() / (num_m as f64)
                    })
                    .collect()
            })
            .collect::<Vec<Vec<f64>>>();

        write_data_to_file(&c_i_j, PATHS[1 + 6 * pidx], FileDataType::Json);

        publish_matlab_script(
            "scripts\\matlab_hw10_helper.m",
            "matlab_hw10_helper",
            "output\\output_hw10\\hw10_helper.pdf",
            PATHS.to_vec(),
        );

        let l_a: Vec<f64> = read_data_from_file(PATHS[2 + 6 * pidx], FileDataType::Json);
        let u_i_a: Vec<Vec<f64>> = read_data_from_file(PATHS[3 + 6 * pidx], FileDataType::Json);

        let u2_i_a: Vec<Vec<f64>> = u_i_a.iter().map(|ui_a| ui_a[..2].to_vec()).collect();

        let zpca_n_a = (0..num_m)
            .map(|n| {
                (0..2)
                    .map(|a| (0..num_n).map(|i| x_n_i[n][i] * u2_i_a[i][a]).sum())
                    .collect()
            })
            .collect::<Vec<Vec<f64>>>();

        let (z1_n, z2_n) = zpca_n_a
            .iter()
            .map(|zn_a| (zn_a[0], zn_a[1]))
            .unzip::<f64, f64, Vec<f64>, Vec<f64>>();

        let f2 = (l_a[0] + l_a[1]) / l_a.iter().sum::<f64>();

        write_data_to_file(&z1_n, PATHS[4 + 6 * pidx], FileDataType::Json);
        write_data_to_file(&z2_n, PATHS[5 + 6 * pidx], FileDataType::Json);
        write_data_to_file(&f2, PATHS[6 + 6 * pidx], FileDataType::Json);
    }

    let hw10q1_duration = hw10q1_start.elapsed();
    println!(
        "Hw 10 question 1 finish! Time elapsed: {:?}",
        hw10q1_duration
    );
}

fn hw10_problem2(rng: &mut ThreadRng) -> () {
    let hw10q2_start = Instant::now();
    println!("Hw 10 question 2 start!");

    let num_m = 600;
    let num_n = 32;
    let num_a = 2;

    let sbar_i = read_data_from_file::<Vec<f64>>(PATHS[19], FileDataType::Json);
    let x_n_i = read_data_from_file::<Vec<Vec<f64>>>(PATHS[20], FileDataType::Json);

    let we0_a_i = (0..num_a)
        .map(|_| {
            (0..=(num_n / 2))
                .map(|_| {
                    let (u1, u2): (f64, f64) = rng.random();
                    let r = (-2.0 * u1.ln()).sqrt();
                    let t = 2.0 * PI * u2;
                    let (z1, z2) = (r * t.cos(), r * t.sin());
                    [0.0 + 0.1 * z1, 0.0 + 0.1 * z2]
                })
                .flatten()
                .take(num_n)
                .collect()
        })
        .collect::<Vec<Vec<f64>>>();

    let wd0_a_i = (0..num_a)
        .map(|_| {
            (0..=(num_n / 2))
                .map(|_| {
                    let (u1, u2): (f64, f64) = rng.random();
                    let r = (-2.0 * u1.ln()).sqrt();
                    let t = 2.0 * PI * u2;
                    let (z1, z2) = (r * t.cos(), r * t.sin());
                    [0.0 + 0.1 * z1, 0.0 + 0.1 * z2]
                })
                .flatten()
                .take(num_n)
                .collect()
        })
        .collect::<Vec<Vec<f64>>>();

    let num_steps = 600;
    let eta = 0.04;

    let loss = (0..=num_steps)
        .scan((we0_a_i, wd0_a_i), |(we_a_i, wd_a_i), step| {
            let z_a_n = (0..num_a)
                .map(|a| {
                    (0..num_m)
                        .map(|n| (0..num_n).map(|k| we_a_i[a][k] * x_n_i[n][k]).sum::<f64>())
                        .collect()
                })
                .collect::<Vec<Vec<f64>>>();

            let xhat_n_i = (0..num_m)
                .map(|n| {
                    (0..num_n)
                        .map(|i| (0..num_a).map(|b| wd_a_i[b][i] * z_a_n[b][n]).sum::<f64>())
                        .collect()
                })
                .collect::<Vec<Vec<f64>>>();

            let r_n_i = (0..num_m)
                .map(|n| (0..num_n).map(|i| xhat_n_i[n][i] - x_n_i[n][i]).collect())
                .collect::<Vec<Vec<f64>>>();

            let loss = (0..num_m)
                .map(|n| (0..num_n).map(|i| r_n_i[n][i] * r_n_i[n][i]).sum::<f64>())
                .sum::<f64>()
                / (2.0 * (num_m as f64));

            if step != 0 {
                let dldwe = (0..num_a)
                    .map(|a| {
                        (0..num_n)
                            .map(|i| {
                                (0..num_n)
                                    .map(|j| {
                                        (0..num_m)
                                            .map(|n| r_n_i[n][j] * wd_a_i[a][j] * x_n_i[n][i])
                                            .sum::<f64>()
                                    })
                                    .sum::<f64>()
                                    / (num_m as f64)
                            })
                            .collect()
                    })
                    .collect::<Vec<Vec<f64>>>();

                let dldwd = (0..num_a)
                    .map(|a| {
                        (0..num_n)
                            .map(|i| {
                                (0..num_m).map(|n| r_n_i[n][i] * z_a_n[a][n]).sum::<f64>()
                                    / (num_m as f64)
                            })
                            .collect()
                    })
                    .collect::<Vec<Vec<f64>>>();

                for (a, wea_i) in we_a_i.iter_mut().enumerate() {
                    for (i, weai) in wea_i.iter_mut().enumerate() {
                        *weai -= eta * dldwe[a][i];
                    }
                }

                for (a, wda_i) in wd_a_i.iter_mut().enumerate() {
                    for (i, wdai) in wda_i.iter_mut().enumerate() {
                        *wdai -= eta * dldwd[a][i];
                    }
                }
                if step == num_steps {
                    let s0orig_i = (0..num_n)
                        .map(|i| x_n_i[0][i] + sbar_i[i])
                        .collect::<Vec<f64>>();
                    let s1orig_i = (0..num_n)
                        .map(|i| x_n_i[1][i] + sbar_i[i])
                        .collect::<Vec<f64>>();

                    let s0rec_i = (0..num_n)
                        .map(|i| {
                            (0..num_a)
                                .map(|b| {
                                    (0..num_n)
                                        .map(|k| wd_a_i[b][i] * we_a_i[b][k] * x_n_i[0][k])
                                        .sum::<f64>()
                                })
                                .sum::<f64>()
                        })
                        .collect::<Vec<f64>>();
                    let s1rec_i = (0..num_n)
                        .map(|i| {
                            (0..num_a)
                                .map(|b| {
                                    (0..num_n)
                                        .map(|k| wd_a_i[b][i] * we_a_i[b][k] * x_n_i[1][k])
                                        .sum::<f64>()
                                })
                                .sum::<f64>()
                        })
                        .collect::<Vec<f64>>();

                    write_data_to_file(&s0orig_i, PATHS[21], FileDataType::Json);
                    write_data_to_file(&s1orig_i, PATHS[22], FileDataType::Json);
                    write_data_to_file(&s0rec_i, PATHS[23], FileDataType::Json);
                    write_data_to_file(&s1rec_i, PATHS[24], FileDataType::Json);
                    write_data_to_file(&z_a_n[0], PATHS[25], FileDataType::Json);
                    write_data_to_file(&z_a_n[1], PATHS[26], FileDataType::Json);
                }
            }

            Some(loss)
        })
        .collect::<Vec<f64>>();

    write_data_to_file(&loss, PATHS[27], FileDataType::Json);

    let hw10q2_duration = hw10q2_start.elapsed();
    println!(
        "Hw 10 question 2 finish! Time elapsed: {:?}",
        hw10q2_duration
    );
}

fn hw10_problem3() -> () {
    let hw10q3_start = Instant::now();
    println!("Hw 10 question 3 start!");

    // write_data_to_file(&error, PATHS[4], FileDataType::Json);

    let hw10q3_duration = hw10q3_start.elapsed();
    println!(
        "Hw 10 question 3 finish! Time elapsed: {:?}",
        hw10q3_duration
    );
}
