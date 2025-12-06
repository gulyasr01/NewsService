use std::collections::HashMap;



struct Subscriber {
    pub min_interest: usize,
    pub max_news_per_sec: f32,
    pub topics: Vec<String>,
}

struct New {
    pub interest: usize,
    pub timestamp: f32,
    pub topics: Vec<String>,
}

struct NewsProvider {
    news: HashMap<usize, New>,
    subs: HashMap<usize, Subscriber>,
    news_for_subs: HashMap<usize, Vec<usize>>,
}

impl NewsProvider {
    pub fn new() -> Self {
        Self { news: HashMap::new(), subs: HashMap::new(), news_for_subs: HashMap::new() }
    }

    pub fn AddSubscription(&mut self, id: usize, min_interest: usize, max_news_per_sec: f32, topics: Vec<String>) -> Result<(), String> {
        let sub = Subscriber {min_interest: min_interest, max_news_per_sec: max_news_per_sec, topics: topics};
        
        for (new_id, new_val) in self.news.iter() {
            if new_val.interest > sub.min_interest {
                let mut found = false;
                for topic in new_val.topics.iter() {
                    for t in sub.topics.iter() {
                        if t == topic {
                            found = true;
                            break;
                        }
                    }
                }
                if found {
                    if let Some(subs) = self.news_for_subs.get_mut(new_id) {
                        subs.push(id);
                    } else {
                        let mut new_subs = Vec::<usize>::new();
                        new_subs.push(id);
                        self.news_for_subs.insert(*new_id, new_subs);
                    }
                }
            }
        }

        _ = self.subs.insert(id, sub); // this updates if exists

        Ok(())
    }

    pub fn NewsReceived(&mut self, id: usize, timestamp: f32, interest: usize, topics: Vec<String>) -> Result<(), String> {
        if let Some(_) = self.news.get(&id) {
            return Err(String::from("this new is already in"));
        }

        let new = New {interest: interest, timestamp: timestamp, topics: topics};
        let mut new_subs = Vec::<usize>::new();
        for (sub_id, sub_val) in self.subs.iter() {
            if sub_val.min_interest > new.interest {
                let mut found = false;
                for topic in new.topics.iter() {
                    for t in sub_val.topics.iter() {
                        if t == topic {
                            found = true;
                            break;
                        }
                    }
                }
                if found {
                    new_subs.push(*sub_id);
                }
            }
        }

        let _ = self.news.insert(id, new);
        let _ = self.news_for_subs.insert(id, new_subs);

        Ok(())
    }

    

}

fn main() {
    println!("Hello, world!");
}
