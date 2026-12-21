use crate::state::AppState;
use crate::ui::widgets::{empty_state, section_header, GameCard};
use gtk4::prelude::*;
use gtk4::{Box, Grid, Orientation};
use launchy_core::Game;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct LibraryPage {
    pub root: Box,
    grid: Grid,
    state: Rc<RefCell<AppState>>,
    on_launch: Rc<dyn Fn(String)>,
}

impl LibraryPage {
    pub fn new(state: Rc<RefCell<AppState>>, on_launch: Rc<dyn Fn(String)>) -> Self {
        let root = Box::new(Orientation::Vertical, 12);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);
        root.append(&section_header(
            "Votre bibliothèque",
            "Lancez un exécutable local ou retrouvez vos favoris.",
        ));
        let grid = Grid::new();
        grid.set_column_spacing(12);
        grid.set_row_spacing(12);
        grid.set_vexpand(true);
        root.append(&grid);
        let page = Self {
            root,
            grid,
            state,
            on_launch,
        };
        page.refresh();
        page
    }

    pub fn refresh(&self) {
        while let Some(child) = self.grid.first_child() {
            self.grid.remove(&child);
        }
        let games: Vec<Game> = self.state.borrow().catalog.iter().cloned().collect();
        if games.is_empty() {
            self.grid.attach(
                &empty_state(
                    "Votre bibliothèque est vide",
                    "Utilisez le bouton Ajouter pour choisir un exécutable.",
                ),
                0,
                0,
                1,
                1,
            );
            return;
        }
        for (index, game) in games.iter().enumerate() {
            let card = GameCard::new(game);
            let game_id = game.id.clone();
            let on_launch = self.on_launch.clone();
            let launch_id = game_id.clone();
            card.launch
                .connect_clicked(move |_| on_launch(launch_id.clone()));
            let state = self.state.clone();
            card.favorite.connect_clicked(move |button| {
                let favorite = {
                    let mut state = state.borrow_mut();
                    let Some(game) = state.catalog.get_mut(&game_id) else {
                        return;
                    };
                    game.favorite = !game.favorite;
                    game.favorite
                };
                if let Err(error) = state.borrow().save() {
                    eprintln!("impossible de sauvegarder le catalogue: {error}");
                }
                button.set_label(if favorite {
                    "Retirer des favoris"
                } else {
                    "Favori"
                });
            });
            self.grid
                .attach(&card.root, (index % 3) as i32, (index / 3) as i32, 1, 1);
        }
    }
}
