// use dualsense_controller::input;
//use dualsense_controller::{DualSense, input};
use dualsense_controller::{button::Button, DualSense};

use std::thread;
use std::time::Duration;
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Recherche de la DualSense...");
    let mut controller = DualSense::run()?;
    println!("Manette connectée !");
    //let mut position_left_stick ;

    // Passe la barre lumineuse en vert pour confirmer la connexion
    controller.set_led_color(0, 255, 0);
    // let mut etat_triangle = false ;

    loop {
        controller.update_input();
        let axe_l2 = controller.get_last_input().l2_axis();
        let axe_r2 = controller.get_last_input().r2_axis();
        print!("\rGâchette L2 : {:3}/255   ", axe_l2);
        print!("Gâchette R2 : {:3}/255   ", axe_r2);
        io::stdout().flush().unwrap();

        // Calcule la barre (de 0 à 20 blocs)
      // let largeur = ((position_left_stick.0 + 1.0) * 50.0) as usize;
      // let barre = "█".repeat(largeur);

        // Affiche sur la même ligne sans saut de ligne (\r)
        //print!("\rStick X : [{:<100}] {:+.2}  ", barre, position_left_stick.0);
        //io::stdout().flush().unwrap();

        if controller.is_button_down(Button::Triangle) {
            // etat_triangle = controller.is_button_down(Button::Triangle);
            controller.set_led_color(155, 0, 0);
            controller.set_rumble_right(155, 0);
        }
        else {
            // etat_triangle = false ;
            controller.set_led_color(0, 155, 0);
            controller.set_rumble_right(0, 0);
        }


      //  if controller.is_button_down(Button::Triangle) {
        //    controller.set_rumble_right(15, 0);
            // controller.set_led_color(255, 0, 0);

        //}

        // Pause de 16 ms (~60 vérifications par seconde) pour ne pas saturer le CPU
        thread::sleep(Duration::from_millis(16));
    }
}

