use macroquad::prelude::*;

#[macroquad::main("Simple Rust Game")]

async fn main(){
    //Gốc tham chiếu

    let position = vec2(100.0, 100.0);
    let r:f32 = 5.0;

    //Khai báo basis(e1,e2)
    let e1 = vec2(1.0, 0.0); 
    let e2 = vec2(0.0, 1.0);

    //Độ lớn k -> (ke1, ke2) -> độ dài sqrt(2k^2)
    let mut k1: f32;
    let mut k2: f32;

    //tốc độ (pixel/giây)
    let speed: f32 = 1000.0;

    //Ví trí hiện tại
    let mut current_pos = position;

    let mut vector_length : f32;
  
    
    //Update state → Render state → Next frame → Repeat.
    //State với render được tách riêng ra
    loop{
        clear_background(BLACK);

        //reset
        k1=0.0;
        k2=0.0;

        //read input
        
        if is_key_down(KeyCode::D){ 
            k1+=1.0;
        }
        if is_key_down(KeyCode::A){ 
            k1-=1.0;
        }
        if is_key_down(KeyCode::W){ 
            k2-=1.0;
        }
        if is_key_down(KeyCode::S){ 
            k2+=1.0;
        }
        let mut u = k1*e1 + k2*e2;

        //normalize 
        if u != Vec2::ZERO{
            //Nếu u khác vector 0 có đủ 2 thành phần khác 0 thì chuẩn hóa
            vector_length = (u.x * u.x + u.y * u.y).sqrt();
            u.x = u.x / vector_length;
            u.y = u.y / vector_length;
        }
        
        //delta time
        let dt = get_frame_time(); //đơn vị giây : f32

        //update pos
        current_pos += u*speed*dt;
        
        //render
        draw_circle(current_pos.x, current_pos.y, r ,ORANGE);
        

        //debug
        if is_key_pressed(KeyCode::P){
            println!("Vị trí hiện tại: {}", current_pos);
        
        }

        //stop condition
        if is_key_pressed(KeyCode::Enter){
            break;
        }
        next_frame().await;
       
    }
    
}