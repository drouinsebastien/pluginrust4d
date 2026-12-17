use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ERRORS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Choosing,
    Playing,
    Won(usize),
}

struct Player {
    session: String,
    name: String,
    seen: Instant,
    game: Option<(u64, usize)>,
    incoming: Option<u64>,
    outgoing: Option<u64>,
}

struct Game {
    players: [Option<u64>; 2],
    status: Status,
    word: String,
    guesses: Vec<char>,
}

impl Game {
    fn new(players: [u64; 2]) -> Self {
        Self {
            players: [Some(players[0]), Some(players[1])],
            status: Status::Choosing,
            word: String::new(),
            guesses: Vec::new(),
        }
    }

    fn set_word(&mut self, seat: usize, word: &str) -> Result<(), &'static str> {
        if seat != 0 || self.status != Status::Choosing {
            return Err("Vous ne pouvez pas choisir le mot.");
        }
        if !(2..=24).contains(&word.len()) || !word.bytes().all(|c| c.is_ascii_uppercase()) {
            return Err("Le mot doit contenir 2 a 24 lettres A-Z sans accent.");
        }
        self.word = word.to_owned();
        self.status = Status::Playing;
        Ok(())
    }

    fn guess(&mut self, seat: usize, letter: &str) -> Result<(), &'static str> {
        if seat != 1 || self.status != Status::Playing {
            return Err("Vous ne pouvez pas proposer de lettre.");
        }
        if letter.len() != 1 || !letter.as_bytes()[0].is_ascii_uppercase() {
            return Err("Proposez une lettre A-Z.");
        }
        let letter = char::from(letter.as_bytes()[0]);
        if self.guesses.contains(&letter) {
            return Err("Lettre deja proposee.");
        }
        self.guesses.push(letter);
        if self.word.chars().all(|c| self.guesses.contains(&c)) {
            self.status = Status::Won(1);
        } else if self.errors() >= MAX_ERRORS {
            self.status = Status::Won(0);
        }
        Ok(())
    }

    fn errors(&self) -> usize {
        self.guesses
            .iter()
            .filter(|&&c| !self.word.contains(c))
            .count()
    }
}

#[derive(Debug)]
enum Input {
    Word(String),
    Guess(String),
    Invite(u64),
    Accept,
    Decline,
    Lobby,
}

fn parse_actions(value: &Value) -> Result<Vec<Input>, String> {
    let actions = match value.get("actions") {
        Some(value) => Some(value.as_array().ok_or("Liste d'actions invalide.")?),
        None => None,
    };
    if actions.is_some_and(|a| a.len() > 32) {
        return Err("Trop d'actions dans une requete.".into());
    }
    let mut result = Vec::new();
    if let Some(actions) = actions {
        for value in actions {
            let action = match value.as_str() {
                Some("accept") => Input::Accept,
                Some("decline") => Input::Decline,
                Some("lobby") => Input::Lobby,
                _ if value.get("word").is_some() => Input::Word(
                    value["word"]
                        .as_str()
                        .filter(|s| s.len() <= 24)
                        .ok_or("Mot invalide.")?
                        .to_owned(),
                ),
                _ if value.get("guess").is_some() => Input::Guess(
                    value["guess"]
                        .as_str()
                        .filter(|s| s.len() <= 1)
                        .ok_or("Lettre invalide.")?
                        .to_owned(),
                ),
                _ => Input::Invite(
                    value
                        .get("invite")
                        .and_then(Value::as_u64)
                        .ok_or("Action inconnue.")?,
                ),
            };
            result.push(action);
        }
    }
    Ok(result)
}

#[derive(Default)]
struct Lobby {
    next_player: u64,
    next_game: u64,
    players: BTreeMap<u64, Player>,
    games: BTreeMap<u64, Game>,
}

impl Lobby {
    fn cancel_invitation(&mut self, id: u64) {
        let (incoming, outgoing) = match self.players.get_mut(&id) {
            Some(player) => (player.incoming.take(), player.outgoing.take()),
            None => return,
        };
        if let Some(other) = incoming.and_then(|id| self.players.get_mut(&id)) {
            if other.outgoing == Some(id) {
                other.outgoing = None;
            }
        }
        if let Some(other) = outgoing.and_then(|id| self.players.get_mut(&id)) {
            if other.incoming == Some(id) {
                other.incoming = None;
            }
        }
    }

    fn leave_game(&mut self, id: u64) {
        let game_id = self.players.get_mut(&id).and_then(|p| p.game.take());
        if let Some((game_id, seat)) = game_id {
            let remove = if let Some(game) = self.games.get_mut(&game_id) {
                game.players[seat] = None;
                if matches!(game.status, Status::Choosing | Status::Playing) {
                    game.status = Status::Won(1 - seat);
                }
                game.players.iter().all(Option::is_none)
            } else {
                false
            };
            if remove {
                self.games.remove(&game_id);
            }
        }
    }

    fn remove_player(&mut self, id: u64) {
        self.cancel_invitation(id);
        self.leave_game(id);
        self.players.remove(&id);
    }

    fn expire(&mut self, now: Instant) {
        let expired: Vec<u64> = self
            .players
            .iter()
            .filter(|(_, p)| now.duration_since(p.seen) >= TIMEOUT)
            .map(|(&id, _)| id)
            .collect();
        for id in expired {
            self.remove_player(id);
        }
    }

    fn invite(&mut self, from: u64, to: u64) -> Result<(), &'static str> {
        let available = |id| {
            self.players
                .get(&id)
                .is_some_and(|p| p.game.is_none() && p.incoming.is_none() && p.outgoing.is_none())
        };
        if from == to || !available(from) || !available(to) {
            return Err("Joueur indisponible ou invitation deja en cours.");
        }
        self.players.get_mut(&from).expect("sender exists").outgoing = Some(to);
        self.players
            .get_mut(&to)
            .expect("recipient exists")
            .incoming = Some(from);
        Ok(())
    }

    fn accept(&mut self, id: u64) -> Result<(), &'static str> {
        let sender = self
            .players
            .get(&id)
            .and_then(|p| p.incoming)
            .ok_or("Aucune invitation a accepter.")?;
        if !self
            .players
            .get(&sender)
            .is_some_and(|p| p.outgoing == Some(id) && p.game.is_none())
        {
            self.cancel_invitation(id);
            return Err("Invitation expiree.");
        }
        self.cancel_invitation(id);
        self.next_game = self
            .next_game
            .checked_add(1)
            .ok_or("Trop de parties creees.")?;
        let game_id = self.next_game;
        self.games.insert(game_id, Game::new([sender, id]));
        self.players.get_mut(&sender).expect("sender exists").game = Some((game_id, 0));
        self.players.get_mut(&id).expect("recipient exists").game = Some((game_id, 1));
        Ok(())
    }

    fn player_view(&self, id: u64) -> Value {
        let player = self.players.get(&id).expect("player exists");
        if let Some((game_id, seat)) = player.game {
            let game = self.games.get(&game_id).expect("game exists");
            let state = match game.status {
                Status::Choosing => "choosing",
                Status::Playing => "playing",
                Status::Won(winner) if winner == seat => "won",
                Status::Won(_) => "lost",
            };
            let opponent_name = game.players[1 - seat]
                .and_then(|id| self.players.get(&id))
                .map_or("Adversaire", |p| p.name.as_str());
            let reveal = seat == 0 || matches!(game.status, Status::Won(_));
            let masked: String = game
                .word
                .chars()
                .map(|c| {
                    if reveal || game.guesses.contains(&c) {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            return json!({"ok":true, "state":state, "role":if seat == 0 {"chooser"} else {"guesser"},
                "word":masked, "guesses":game.guesses.iter().collect::<String>(),
                "errors":game.errors(), "opponent_name":opponent_name});
        }
        let available: Vec<Value> = self
            .players
            .iter()
            .filter(|(other_id, p)| {
                **other_id != id && p.game.is_none() && p.incoming.is_none() && p.outgoing.is_none()
            })
            .map(|(&other_id, p)| json!({"id":other_id, "name":p.name}))
            .collect();
        let name = |other: Option<u64>| {
            other
                .and_then(|id| self.players.get(&id))
                .map(|p| p.name.clone())
        };
        json!({"ok":true, "state":"lobby", "available":available,
            "incoming":name(player.incoming), "outgoing":name(player.outgoing)})
    }

    fn request(&mut self, input: &Value, now: Instant) -> Result<Value, String> {
        let session = input
            .get("session")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && s.len() <= 256)
            .ok_or("Session 4D absente ou invalide.")?;
        let op = input
            .get("op")
            .and_then(Value::as_str)
            .ok_or("Operation absente.")?;
        if op != "poll" && op != "leave" {
            return Err("Operation inconnue.".into());
        }
        let actions = parse_actions(input)?;
        let existing = self
            .players
            .iter()
            .find(|(_, p)| p.session == session)
            .map(|(&id, _)| id);
        if op == "poll" {
            if let Some(player) = existing.and_then(|id| self.players.get_mut(&id)) {
                player.seen = now;
            }
        }
        self.expire(now);
        if op == "leave" {
            if let Some(id) = existing {
                self.remove_player(id);
            }
            return Ok(json!({"ok":true}));
        }
        let id = match existing {
            Some(id) => id,
            None => {
                self.next_player = self
                    .next_player
                    .checked_add(1)
                    .ok_or("Trop de joueurs enregistres.")?;
                let id = self.next_player;
                let name = input
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty() && s.chars().count() <= 80)
                    .map_or_else(|| format!("Joueur {id}"), |s| s.to_owned());
                self.players.insert(
                    id,
                    Player {
                        session: session.to_owned(),
                        name,
                        seen: now,
                        game: None,
                        incoming: None,
                        outgoing: None,
                    },
                );
                id
            }
        };
        let player = self.players.get_mut(&id).expect("player exists");
        player.seen = now;
        let mut notice = None;
        for action in actions {
            let result = match action {
                Input::Invite(target) => self.invite(id, target),
                Input::Accept => self.accept(id),
                Input::Decline => {
                    self.cancel_invitation(id);
                    Ok(())
                }
                Input::Lobby => match self.players.get(&id).and_then(|p| p.game) {
                    Some((game_id, _)) if matches!(self.games[&game_id].status, Status::Won(_)) => {
                        self.leave_game(id);
                        Ok(())
                    }
                    _ => Err("La partie est encore en cours."),
                },
                Input::Word(word) => {
                    if let Some((game_id, seat)) = self.players.get(&id).and_then(|p| p.game) {
                        let game = self.games.get_mut(&game_id).expect("game exists");
                        game.set_word(seat, &word)
                    } else {
                        Err("Aucune partie en cours.")
                    }
                }
                Input::Guess(letter) => {
                    if let Some((game_id, seat)) = self.players.get(&id).and_then(|p| p.game) {
                        self.games
                            .get_mut(&game_id)
                            .expect("game exists")
                            .guess(seat, &letter)
                    } else {
                        Err("Aucune partie en cours.")
                    }
                }
            };
            if let Err(message) = result {
                notice = Some(message);
            }
        }
        let mut view = self.player_view(id);
        if let Some(message) = notice {
            view["notice"] = json!(message);
        }
        Ok(view)
    }
}

pub fn request(input: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("JSON invalide : {e}"))?;
    static LOBBY: OnceLock<Mutex<Lobby>> = OnceLock::new();
    LOBBY
        .get_or_init(|| Mutex::new(Lobby::default()))
        .lock()
        .map_err(|_| "Etat serveur indisponible.".to_string())?
        .request(&value, Instant::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poll(lobby: &mut Lobby, now: Instant, session: &str, actions: Value) -> Value {
        lobby
            .request(
                &json!({"op":"poll", "session":session, "name":session, "actions":actions}),
                now,
            )
            .unwrap()
    }

    fn start(lobby: &mut Lobby, now: Instant) {
        poll(lobby, now, "a", json!([]));
        poll(lobby, now, "b", json!([]));
        poll(lobby, now, "a", json!([{"invite":2}]));
        assert_eq!(
            poll(lobby, now, "b", json!(["accept"]))["state"],
            "choosing"
        );
    }

    #[test]
    fn secret_roles_and_guesses_are_enforced() {
        let now = Instant::now();
        let mut lobby = Lobby::default();
        start(&mut lobby, now);
        assert!(poll(&mut lobby, now, "b", json!([{"word":"CHAT"}]))["notice"].is_string());
        assert!(poll(&mut lobby, now, "a", json!([{"word":"ÉTÉ"}]))["notice"].is_string());
        assert!(poll(&mut lobby, now, "a", json!([{"word":"A"}]))["notice"].is_string());
        poll(&mut lobby, now, "a", json!([{"word":"CHAT"}]));
        let view = poll(&mut lobby, now, "b", json!([]));
        assert_eq!(view["word"], "____");
        assert!(!view.to_string().contains("CHAT"));
        assert!(poll(&mut lobby, now, "a", json!([{"guess":"C"}]))["notice"].is_string());
        let view = poll(&mut lobby, now, "b", json!([{"guess":"C"},{"guess":"Z"}]));
        assert_eq!(view["word"], "C___");
        assert_eq!(view["errors"], 1);
        let view = poll(&mut lobby, now, "b", json!([{"guess":"Z"}]));
        assert_eq!(view["errors"], 1);
        assert!(view["notice"].is_string());
        assert_eq!(
            poll(
                &mut lobby,
                now,
                "b",
                json!([{"guess":"H"},{"guess":"A"},{"guess":"T"}])
            )["state"],
            "won"
        );
        assert_eq!(poll(&mut lobby, now, "a", json!([]))["state"], "lost");
    }

    #[test]
    fn six_wrong_letters_end_game_and_reveal_word() {
        let now = Instant::now();
        let mut lobby = Lobby::default();
        start(&mut lobby, now);
        poll(&mut lobby, now, "a", json!([{"word":"BONJOUR"}]));
        let view = poll(
            &mut lobby,
            now,
            "b",
            json!([{"guess":"A"},{"guess":"C"},{"guess":"D"},{"guess":"E"},{"guess":"F"},{"guess":"G"}]),
        );
        assert_eq!(view["state"], "lost");
        assert_eq!(view["word"], "BONJOUR");
        assert_eq!(view["errors"], 6);
        assert_eq!(poll(&mut lobby, now, "a", json!([]))["state"], "won");
        assert_eq!(
            poll(&mut lobby, now, "b", json!(["lobby"]))["state"],
            "lobby"
        );
    }

    #[test]
    fn invitations_disconnects_and_independent_games() {
        let now = Instant::now();
        let mut lobby = Lobby::default();
        for i in 0..4 {
            poll(&mut lobby, now, &i.to_string(), json!([]));
        }
        poll(&mut lobby, now, "0", json!([{"invite":2}]));
        assert_eq!(poll(&mut lobby, now, "1", json!([]))["incoming"], "0");
        poll(&mut lobby, now, "1", json!(["accept"]));
        poll(&mut lobby, now, "2", json!([{"invite":4}]));
        poll(&mut lobby, now, "3", json!(["accept"]));
        lobby
            .request(&json!({"op":"leave","session":"1"}), now)
            .unwrap();
        assert_eq!(poll(&mut lobby, now, "0", json!([]))["state"], "won");
        assert_eq!(poll(&mut lobby, now, "2", json!([]))["state"], "choosing");
        let later = now + TIMEOUT;
        assert_eq!(poll(&mut lobby, later, "2", json!([]))["state"], "won");
    }

    #[test]
    fn malformed_actions_do_not_register_player() {
        let mut lobby = Lobby::default();
        assert!(lobby
            .request(
                &json!({"session":"a", "op":"poll", "actions":[{"guess":"too long"}]}),
                Instant::now()
            )
            .is_err());
        assert!(lobby.players.is_empty());
    }
}
