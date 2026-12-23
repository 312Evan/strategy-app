use crate::{elements::paint::Paint, pages::page::Page};

struct Field {
    paint: Paint,
}

impl Field {
    fn new(paint: Paint) -> Self{
        Self {
            paint
        }
    }
}

impl Page for Field{
    fn show(&self) {
        
    }

    fn close(&self) {
        
    }
}