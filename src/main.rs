pub(crate) use crossterm::style::Print;
use dualsense_controller::{button::Button, DualSense};
use std::{thread};
use std::time::Duration;
use std::io::{stdout};
use crossterm::{ ExecutableCommand, cursor, terminal};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Recherche de la DualSense...");
    let mut controller = DualSense::run()?;
    println!("Manette connectée !");

    stdout().execute(terminal::Clear(terminal::ClearType::All)).unwrap();

    // Passe la barre lumineuse en vert pour confirmer la connexion
    controller.set_led_color(0, 255, 0);

    loop {
        controller.update_input();
        gachettes(&controller);

        if controller.is_button_down(Button::Triangle) {
            controller.set_led_color(155, 0, 0);
            controller.set_rumble_right(155, 0);
        }
        else {
            controller.set_led_color(0, 155, 0);
            controller.set_rumble_right(0, 0);
        }

        // Pause de 16 ms (~60 vérifications par seconde) pour ne pas saturer le CPU
        thread::sleep(Duration::from_millis(16));
    }
// fonction gachettes, la partie entre parenthèses est obligatoire pour que cette fonction puisse accéder à la variable dualsense.
    fn gachettes(controller: &DualSense) {
        let axe_l2 = controller.get_last_input().l2_axis();
        let axe_r2 = controller.get_last_input().r2_axis();

        let mut stdout = stdout();
        stdout.execute(cursor::MoveTo(0,0)).unwrap();
        stdout.execute(Print("=== Test manette Dualsense ===")).unwrap();
        // Axe L2


        stdout.execute(cursor::MoveTo(0,2)).unwrap();
        stdout.execute(Print("Valeur brute L2")).unwrap();
        stdout.execute(cursor::MoveTo(2,3)).unwrap();
        stdout.execute(Print(format!("{:3}/255", axe_l2))).unwrap();

        // Axe R2

        stdout.execute(cursor::MoveTo(20,2)).unwrap();
        stdout.execute(Print("Valeur brute R2")).unwrap();
        stdout.execute(cursor::MoveTo(22,3)).unwrap();
        stdout.execute(Print(format!("{:3}/255", axe_r2))).unwrap();
    }
}

