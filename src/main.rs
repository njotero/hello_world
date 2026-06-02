use plotters::prelude::*;

fn main() {
    let root = BitMapBackend::new("sine.png", (800, 600))
        .into_drawing_area();

    root.fill(&WHITE).unwrap();

    let mut chart = ChartBuilder::on(&root)
        .caption("Sine Wave", ("sans-serif", 40))
        .margin(20)
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d(0f64..6.28f64, -1.2f64..1.2f64)
        .unwrap();

    chart.configure_mesh().draw().unwrap();

    chart.draw_series(LineSeries::new(
        (0..628).map(|x| {
            let x = x as f64 / 100.0;
            (x, x.sin())
        }),
        &RED,
    )).unwrap();

    root.present().unwrap();
}