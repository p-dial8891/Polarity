use crate::tui::home::{foreground::views::{View1,View2}, 
    ModelCommand::{
		self, 
		Init,
		SelectNext,
		SelectPrevious,
		AddTrack,
		RemoveTrack,
		TogglePlay,
		Refresh,
		PageUp,
		PageDown
	}, 
	ViewCommand::{
		Noop as ViewNoop,
		Init as ViewInit,
		PlayTrack,
		Draw,
	}		
};
use crate::tui::{Components, Compute,};
use ratatui::DefaultTerminal;
use crate::tui::input::Input;
use crate::tui::home::{State, Output1, Output2};
use crate::polaris::{self, polarisHandle};
use std::rc::Rc;
use std::sync::mpsc::{Sender, Receiver};
use ratatui::widgets::{ListState};
use std::collections::VecDeque;
use tokio::task;
use std::path::Path;

#[derive(Clone)]
pub struct Model1 {
    pub data: polarisHandle,
	pub cmd: ModelCommand
}


#[derive(Clone)]
pub struct Model2 {
	pub cmd: ModelCommand
}

pub struct PlaybackState {
    pub start : bool,
	pub selection : ListState
}

pub struct ComponentState {
    pub start: bool,
	pub task: Option<task::JoinHandle<()>>,
	pub rx: Receiver<Option<task::JoinHandle<()>>>,
	pub rx_refresh: Receiver<()>,
    pub playlist: VecDeque<usize>,
	pub polaris_data : Vec<(String,String)>,
	pub list: Vec<String>,
	pub disk_list: Vec<bool>,
	pub disk_list_state: ListState,
	pub toggle: bool,
	pub tx : Sender<Option<task::JoinHandle<()>>>,
	pub tx_refresh: Sender<()>,
	pub selection: ListState,
	pub playback: PlaybackState,
	pub filtered_list : Vec<(usize, String)>,
	pub edit_len: i16,
	pub buffer: [u8;128],
	pub cursor: bool,
	pub ascii_buf: String,
	pub ascii_buf_with_cursor: String
}

async fn getNextTrack(list: &Vec<(String,String)>, s: &VecDeque<usize>) -> String {
    //let mut list_polaris = polaris::getIterator(h).await;
    let index = s.get(0).unwrap();
    list.iter().nth(*index).unwrap().1.clone()
}

fn get_disk_list(list: &Vec<(String,String)>) -> Vec<bool> {
	let mut output = Vec::<bool>::new();
	for (_, path) in list {
		let mut current_path = String::from("music/");
		current_path.extend([path.as_str()]);
		let final_path = Path::new(&current_path);
		output.push(final_path.exists());
	}
	output
}

impl Compute for Model1 {
    type State = State;
    type Output = Output1;

    async fn compute(
	    mut self, 
		s: &mut State, 
		t: &mut DefaultTerminal, 
		_: &mut Input,
	) -> Self::Output {
		
		let mut state_data = s;
		
		match self.cmd {
			
			Init => { 
			    state_data.polaris_data = polaris::getIterator(self.data.clone())
					.await
					.collect::<Vec<(String,String)>>();
			    state_data.list = polaris::getIterator(self.data.clone())
					.await
					.map(|x| x.0)
					.collect::<Vec<String>>();
				state_data.disk_list = get_disk_list(&state_data.polaris_data);

                eprintln!("<Model> : intialised.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : ViewInit
					} 
				);
		    },

			SelectNext => {
				let i = match state_data.selection.selected() {
					Some(i) => {
						if i >= state_data.list.len() - 1 {
							0
						} else {
							i + 1
						}
					}
					None => 0,
				};
				state_data.selection.select(Some(i));
				state_data.disk_list_state.select(Some(i));
                eprintln!("<Model> : next track selected.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);
			},

			PageDown => {
				let i = match state_data.selection.selected() {
					Some(i) => {
						let j = i + ( (t.size().unwrap().height / 2 ) as usize) - 1;
						if j >= ( state_data.list.len() - 1 ) {
							0
						} else {
							j
						}
					}
					None => 0,
				};
				state_data.selection.select(Some(i));
				state_data.disk_list_state.select(Some(i));
                eprintln!("<Model> : next track selected.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);
			},

			PageUp => {
				let i = match state_data.selection.selected() {
					Some(i) => {
						if i < ( ( ( t.size().unwrap().height / 2 ) - 1 ) as usize ) {
							state_data.list.len() - 1
						}
						else {
							i - ( ( ( t.size().unwrap().height / 2 ) - 1 ) as usize )
						}
					}
					None => 0,
				};
				state_data.selection.select(Some(i));
				state_data.disk_list_state.select(Some(i));
                eprintln!("<Model> : previous track selected.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);
			},

			SelectPrevious => {
				let i = match state_data.selection.selected() {
					Some(i) => {
						if i == 0 {
							state_data.list.len() - 1
						} else {
							i - 1
						}
					}
					None => 0,
				};
				state_data.selection.select(Some(i));
				state_data.disk_list_state.select(Some(i));
                eprintln!("<Model> : previous track selected.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);
			},

            AddTrack => {
				state_data.playlist.push_back(
					state_data.selection.selected().unwrap());

                eprintln!("<Model> : New track added to playlist.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);				
            },				

            RemoveTrack => {
				if let Some(i) = state_data.playlist.iter().position(
				    |x| { *x == state_data.selection.selected().unwrap() } 
				) {
				    state_data.playlist.remove(i);
				}

                eprintln!("<Model> : Track removed from playlist.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw
					} 
				);				
            },	

			Refresh => {
				eprintln!("<Model> : Refreshing view.");
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : Draw 
					} 
				);
			},
			_ => {	
                //eprintln!("<Model> : Noop.");			
			    return Self::Output::View(View1 {
                        data : self.data,
			            cmd : ViewNoop 
					} 
				);		
			}
		}
    }
}

impl Compute for Model2 {
    type State = State;
    type Output = Output2;

    async fn compute(
	    mut self, 
		s: &mut State, 
		_: &mut DefaultTerminal, 
		_: &mut Input,
	) -> Self::Output {
		
		let mut state_data = s;
		
		match self.cmd {
			
            TogglePlay => {
                state_data.toggle = !state_data.toggle;

				if state_data.toggle && !state_data.playlist.is_empty() {
    				let next = getNextTrack(&state_data.polaris_data, &state_data.playlist).await;
					eprintln!("<Model> : Next track selected {}",next);
    				return Self::Output::View(View2 { 
		    		        cmd : PlayTrack( next ) 
					    } 
					);
				} else 
				if state_data.toggle {
					state_data.toggle = false;
					return Self::Output::View(View2 { 
					    	cmd : Draw
						} 
					);
				}

				return Self::Output::View(View2 {
					    cmd : ViewNoop 
					} 
				);
			},

			_ => {	
			
                //eprintln!("<Model> : Noop.");			
			    return Self::Output::View(View2 {
			        cmd : ViewNoop 
					} 
				);		
			}
		}
    }
}
