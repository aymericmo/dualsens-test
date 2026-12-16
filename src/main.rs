pub(crate) use crossterm::style::Print;
//use std::io::Stdout;
use dualsense_controller::{button::Button, DualSense};
use std::thread;
use std::time::Duration;
use std::io::{stdout, Stdout, Write};
use crossterm::{ExecutableCommand, cursor, terminal};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Recherche de la DualSense...");
    let mut controller = DualSense::run()?;
    let mut stdout = stdout();
    println!("Manette connectée !");

    stdout.execute(terminal::Clear(terminal::ClearType::All)).unwrap();
    stdout.execute(cursor::Hide).unwrap();

    // Passe la barre lumineuse en vert pour confirmer la connexion
    controller.set_led_color(0, 255, 0);

    loop {
        controller.update_input();
        gachettes(&controller, &stdout);
        joysticks(&controller, &stdout);
        divers(&controller, &stdout);

        if controller.is_button_down(Button::Triangle) {
            controller.set_led_color(155, 0, 0);
            controller.set_rumble_right(155, 0);
        } else {
            controller.set_led_color(0, 155, 0);
            controller.set_rumble_right(0, 0);
        }

        // Pause de 16 ms (~60 vérifications par seconde) pour ne pas saturer le CPU
        thread::sleep(Duration::from_millis(16));
    }
}

fn gachettes(controller: &DualSense, mut stdout: &Stdout) {
    let axe_l2 = controller.get_last_input().l2_axis() as f32 / 255.0;
    let axe_r2 = controller.get_last_input().r2_axis() as f32 / 255.0;


    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
    stdout.execute(Print("=== Test manette Dualsense ===")).unwrap();

    // Dessiner les nouvelles valeurs et les barres de progression
    stdout.execute(cursor::MoveTo(0, 2)).unwrap();
    stdout.execute(Print("Valeur brute L2")).unwrap();
    stdout.execute(cursor::MoveTo(2, 3)).unwrap();
    stdout.execute(Print(format!("{:3.0}/255", axe_l2 * 100.0))).unwrap();
    stdout.execute(cursor::MoveTo(0, 4)).unwrap();
    let barre_l2 = "#".repeat((axe_l2 * 10.0).round() as usize);
    let barre_l2 = format!("{:>10}", barre_l2);
    stdout.execute(Print(barre_l2)).unwrap();

    stdout.execute(cursor::MoveTo(20, 2)).unwrap();
    stdout.execute(Print("Valeur brute R2")).unwrap();
    stdout.execute(cursor::MoveTo(22, 3)).unwrap();
    stdout.execute(Print(format!("{:3.0}/255", axe_r2 * 100.0))).unwrap();
    stdout.execute(cursor::MoveTo(22, 4)).unwrap();
    let barre_r2 = "#".repeat((axe_r2 * 10.0).round() as usize);
    let barre_r2 = format!("{:10}", barre_r2);
    stdout.execute(Print(barre_r2)).unwrap();

    stdout.flush().unwrap();
}

fn joysticks(controller: &DualSense, mut stdout: &Stdout) {


    let joystick_gauche: (f32, f32) = controller.get_left_stick_normalized();
    let joystick_droit:(f32, f32) = controller.get_right_stick_normalized();
    //Récup et affichage des valeurs du stick gauche
    stdout.execute(cursor::MoveTo(0,5)).unwrap();
    stdout.execute(Print("Joystick gauche")).unwrap();
    stdout.execute(cursor::MoveTo(0,6)).unwrap();
    stdout.execute(Print(format!("X: {:+1.3}/1.000", joystick_gauche.0))).unwrap();
    stdout.execute(terminal::Clear(terminal::ClearType::UntilNewLine)).unwrap();
    stdout.execute(cursor::MoveTo(0,7)).unwrap();
    stdout.execute(Print(format!("Y: {:+1.3}/1.000", joystick_gauche.1))).unwrap();
    stdout.execute(terminal::Clear(terminal::ClearType::UntilNewLine)).unwrap();
    
    
    //Récup et affichage des valeurs du stick droite
    stdout.execute(cursor::MoveTo(21,5)).unwrap();
    stdout.execute(Print("Joystick droit")).unwrap();
    stdout.execute(cursor::MoveTo(21,6)).unwrap();
    stdout.execute(Print(format!("X: {:+1.3}/1.000", joystick_droit.0))).unwrap();
    stdout.execute(terminal::Clear(terminal::ClearType::UntilNewLine)).unwrap();
    stdout.execute(cursor::MoveTo(21,7)).unwrap();
    stdout.execute(Print(format!("Y: {:+1.3}/1.000", joystick_droit.1))).unwrap();
    stdout.execute(terminal::Clear(terminal::ClearType::UntilNewLine)).unwrap();

}

fn divers(controller: &DualSense, mut stdout: &Stdout){
    let etat_batterie = controller.get_last_input().battery_state();
    stdout.execute(cursor::MoveTo(50, 3)).unwrap();
    stdout.execute(Print(format!("{:?}", etat_batterie))).unwrap();
    stdout.execute(terminal::Clear(terminal::ClearType::UntilNewLine)).unwrap();
}


