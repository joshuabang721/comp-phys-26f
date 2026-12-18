use std::time::Instant;

use dataio::dataio::{FileDataType, publish_matlab_script, write_data_to_file};

const PATHS: [&str; 7] = [
    "output\\output_hw09\\p1_initial_loss_true.json",
    "output\\output_hw09\\p1_initial_loss_sim.json",
    "output\\output_hw09\\p1_dLdw1_true.json",
    "output\\output_hw09\\p1_dLdw1_sim.json",
    "output\\output_hw09\\p2_initial_loss_gradient.json",
    "output\\output_hw09\\p2_final_params.json",
    "output\\output_hw09\\p2_loss.json",
];

pub fn homework09v2() -> () {
    let hw09v2_start = Instant::now();
    println!("Homework 09 start!");

    let run_hw09question1 = false;
    let run_hw09question2 = false;
    let run_hw09matlab = true;

    if run_hw09question1 {
        hw09_question1();
    }
    if run_hw09question2 {
        hw09_question2();
    }
    if run_hw09matlab {
        publish_matlab_script(
            "scripts\\matlab_hw09v2.m",
            "matlab_hw09v2",
            "output\\output_hw09\\hw09_document.pdf",
            PATHS.to_vec(),
        );
    }

    let hw09v2_duration = hw09v2_start.elapsed();
    println!("Homework 09 finish! Time elapsed: {:?}", hw09v2_duration);
}

fn hw09_question1() -> () {
    let xy_m = vec![
        (-2.0, 0.018316),
        (-1.5, 0.105399),
        (-1.0, 0.367879),
        (-0.5, 0.778801),
        (0.0, 1.000000),
        (0.5, 0.778801),
        (1.0, 0.367879),
        (1.5, 0.105399),
        (2.0, 0.018316),
    ];

    let ((w1, b1, v1), (w2, b2, v2), c) =
        ((0.7f64, 0.2f64, 0.6f64), (-0.9f64, 0.4f64, 0.5f64), 0.0f64);

    let loss =
        |xy_m: &[(f64, f64)],
         ((w1, b1, v1), (w2, b2, v2), c): ((f64, f64, f64), (f64, f64, f64), f64)| {
            xy_m.iter()
                .map(|(xm, ym)| {
                    let z1 = w1 * xm + b1;
                    let z2 = w2 * xm + b2;

                    let a1 = z1.tanh();
                    let a2 = z2.tanh();

                    let y = v1 * a1 + v2 * a2 + c;

                    let r = y - ym;
                    let lm = 0.5 * r * r;
                    lm
                })
                .sum::<f64>()
        };

    let loss0_true = 0.546204;
    let loss0_sim = loss(&xy_m, ((w1, b1, v1), (w2, b2, v2), c));

    write_data_to_file(&loss0_true, PATHS[0], FileDataType::Json);
    write_data_to_file(&loss0_sim, PATHS[1], FileDataType::Json);
    /*
    dl/dy = y - Ym
    dy/da1 = v1
    da1/dz1 = 1 - tanh^2(z1)
    dz1/dw1 = x = Xm
    dL/dw1 = sum(dl/dy*dy/da1*da1/dz1*dz1/dw1)
        = sum((y - Ym)*(v1)*(1 - tanh^2(z1))*(Xm))
        = X1*(y1 - Y1)*v1*(1 - tanh^2(z1)) + X2*(y2 - Y2)*v2*(1 - tanh^2(z2)) + ...
    */

    let dldw1_true = xy_m
        .iter()
        .map(|(xm, ym)| {
            let z1 = w1 * xm + b1;
            let z2 = w2 * xm + b2;

            let a1 = z1.tanh();
            let a2 = z2.tanh();

            let y = v1 * a1 + v2 * a2 + c;

            let dldy = y - ym;
            let dyda1 = v1;
            let da1dz1 = {
                let k = z1.tanh();
                1.0 - k * k
            };
            let dz1dw1 = *xm;

            dldy * dyda1 * da1dz1 * dz1dw1
        })
        .sum::<f64>();
    let h = [0.01, 0.0001, 0.000001, 0.00000001];
    let dldw1_sim = h.map(|h| {
        (loss(&xy_m, ((w1 + h, b1, v1), (w2, b2, v2), c))
            - loss(&xy_m, ((w1 - h, b1, v1), (w2, b2, v2), c)))
            / (2.0 * h)
    });

    write_data_to_file(&dldw1_true, PATHS[2], FileDataType::Json);
    write_data_to_file(&dldw1_sim, PATHS[3], FileDataType::Json);
}

fn hw09_question2() -> () {
    /*
        dLdw1    = sum(dldy*dyda1*da1dz1*dz1dw1)
        dLdb1    = sum(dldy*dyda1*da1dz1*dz1db1)
        dLdv1    = sum(dldy*dydv1)
        dLdw2    = sum(dldy*dyda2*da2dz2*dz2dw2)
        dLdb2    = sum(dldy*dyda2*da2dz2*dz2db2)
        dLdv2    = sum(dldy*dydv2)
        dLdc     = sum(dldy*dydc)

        dldy = y - Y
        dyda1    = v1;
        dyda2    = v2;
        da1dz1   = 1 - tanh^2(z1)
        da2dz2   = 1 - tanh^2(z2)
        dz1dw1   = x
        dz2dw2   = x
        dz1db1   = 1
        dz2db2   = 1
        dydv1    = a1
        dydv2    = a2
        dydc     = 1
    */

    let xy_m = vec![
        (-2.0, 0.018316),
        (-1.5, 0.105399),
        (-1.0, 0.367879),
        (-0.5, 0.778801),
        (0.0, 1.000000),
        (0.5, 0.778801),
        (1.0, 0.367879),
        (1.5, 0.105399),
        (2.0, 0.018316),
    ];

    let k = (0..=500).collect::<Vec<usize>>();

    let theta0 = (0.7f64, 0.2f64, 0.6f64, -0.9f64, 0.4f64, 0.5f64, 0.0f64);

    let dz1db1 = 1.0;
    let dz2db2 = 1.0;
    let dydc = 1.0;

    let eta = 0.05;
    let loss_k = k
        .iter()
        .scan(theta0, |(w1, b1, v1, w2, b2, v2, c), &k| {
            let dyda1 = *v1;
            let dyda2 = *v2;

            let (loss, dldw1, dldb1, dldv1, dldw2, dldb2, dldv2, dldc) = xy_m.iter().fold(
                (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
                |(loss, dldw1, dldb1, dldv1, dldw2, dldb2, dldv2, dldc), (xm, ym)| {
                    let z1 = *w1 * *xm + *b1;
                    let z2 = *w2 * *xm + *b2;

                    let a1 = z1.tanh();
                    let a2 = z2.tanh();

                    let y = *v1 * a1 + *v2 * a2 + *c;
                    let r = y - *ym;

                    let lm = 0.5 * r * r;

                    let dldy = r;
                    let da1dz1 = 1.0 - a1 * a1;
                    let da2dz2 = 1.0 - a2 * a2;
                    let dz1dw1 = *xm;
                    let dz2dw2 = *xm;
                    let dydv1 = a1;
                    let dydv2 = a2;

                    let dw1 = dldy * dyda1 * da1dz1 * dz1dw1;
                    let db1 = dldy * dyda1 * da1dz1 * dz1db1;
                    let dv1 = dldy * dydv1;
                    let dw2 = dldy * dyda2 * da2dz2 * dz2dw2;
                    let db2 = dldy * dyda2 * da2dz2 * dz2db2;
                    let dv2 = dldy * dydv2;
                    let dc = dldy * dydc;

                    (
                        loss + lm,
                        dldw1 + dw1,
                        dldb1 + db1,
                        dldv1 + dv1,
                        dldw2 + dw2,
                        dldb2 + db2,
                        dldv2 + dv2,
                        dldc + dc,
                    )
                },
            );

            *w1 += -eta * dldw1;
            *b1 += -eta * dldb1;
            *v1 += -eta * dldv1;
            *w2 += -eta * dldw2;
            *b2 += -eta * dldb2;
            *v2 += -eta * dldv2;
            *c += -eta * dldc;

            if k == 0 {
                write_data_to_file(
                    &[loss, dldw1, dldb1, dldv1, dldw2, dldb2, dldv2, dldc],
                    PATHS[4],
                    FileDataType::Json,
                );
            }

            if k == 500 {
                write_data_to_file(
                    &[*w1, *b1, *v1, *w2, *b2, *v2, *c],
                    PATHS[5],
                    FileDataType::Json,
                );
            }

            Some(loss)
        })
        .collect();
    write_data_to_file::<Vec<f64>>(&loss_k, PATHS[6], FileDataType::Json);
}
