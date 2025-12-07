use std::{cmp::Ordering, collections::HashMap};



struct Subscriber {
    pub min_interest: usize,
    pub max_news_per_sec: usize,
    pub topics: Vec<String>,
}

struct New {
    pub interest: usize,
    pub timestamp: f32,
    pub topics: Vec<String>,
}

struct SubNew {
    ts: u32,
    new_id: usize,
    interest: usize,
}

impl SubNew {
    pub fn compare(a: &Self, b: &Self) -> Ordering {
        let ord = a.interest.cmp(&b.interest);
        if ord != Ordering::Equal {
            return ord;
        }
        let ord = a.ts.cmp(&b.ts);
        if ord != Ordering::Equal {
            return ord;
        }
        return a.new_id.cmp(&b.new_id);
    }
}

struct NewsProvider {
    news: HashMap<usize, New>,
    subs: HashMap<usize, Subscriber>, // todo maybe user can be a vector
    sub_news: HashMap<usize, Vec<SubNew>>,
}

impl NewsProvider {
    pub fn new() -> Self {
        Self { news: HashMap::new(), subs: HashMap::new(), sub_news: HashMap::new() }
    }

    pub fn AddSubscription(&mut self, id: usize, min_interest: usize, max_news_per_sec: usize, topics: Vec<String>) -> Result<(), String> {
        let sub = Subscriber {min_interest: min_interest, max_news_per_sec: max_news_per_sec, topics: topics};
        let mut sub_news = Vec::<SubNew>::new();
        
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
                    let sub_new = SubNew {ts: new_val.timestamp.to_bits(), new_id: *new_id, interest: new_val.interest};
                    let index = sub_news.binary_search_by_key(&sub_new.ts, |p| p.ts).unwrap_or_else(|i| i);
                    sub_news.insert(index, sub_new);
                }
            }
        }

        let _ = self.subs.insert(id, sub); // this updates if exists
        let _ = self.sub_news.insert(id, sub_news);

        Ok(())
    }

    pub fn NewsReceived(&mut self, id: usize, timestamp: f32, interest: usize, topics: Vec<String>) -> Result<(), String> {
        if let Some(_) = self.news.get(&id) {
            return Err(String::from("this new is already in"));
        }

        let new = New {interest: interest, timestamp: timestamp, topics: topics};

        for (sub_id, sub_val) in self.subs.iter() {
            if sub_val.min_interest <= new.interest {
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
                    let sub_new = SubNew {ts: new.timestamp.to_bits(), new_id: id, interest: new.interest};
                    let sub_news = match self.sub_news.get_mut(sub_id) {
                        Some(v) => v,
                        None => {
                            return Err(String::from("sub does not have hasmap"));
                        }
                    };
                    let index = sub_news.binary_search_by_key(&sub_new.ts, |p| p.ts).unwrap_or_else(|i| i);
                    sub_news.insert(index, sub_new);
                }
            }
        }

        let _ = self.news.insert(id, new);

        Ok(())
    }

    pub fn Publish(&self, timestamp: f32, maxAge: f32) -> HashMap<usize, Vec<usize>> {
        let from = (timestamp - maxAge).to_bits();
        let to = timestamp.to_bits();
        let mut retval = HashMap::<usize, Vec<usize>>::new();

        for (sub_id, sub_news) in self.sub_news.iter() {
            let start_idx = sub_news.binary_search_by_key(&from, |p| p.ts).unwrap_or_else(|i| i);
            let end_idx = sub_news.binary_search_by_key(&to, |p| p.ts).unwrap_or_else(|i| i);
            
            let sub_news_slice = &sub_news[start_idx..end_idx];
            let window_size = self.subs.get(sub_id).unwrap().max_news_per_sec; // todo fix the unwrap
            if window_size < sub_news_slice.len() {
                let top_new_ids = Self::top_n(sub_news_slice, window_size);
                for subnew_id in top_new_ids.iter() {
                    if let Some(v) = retval.get_mut(&sub_news_slice[*subnew_id].new_id) {
                        v.push(*sub_id);
                    } else {
                        retval.insert(sub_news_slice[*subnew_id].new_id, vec![*sub_id]);
                    }
                }
            } else {
                for subnew in sub_news_slice.iter() {
                    if let Some(v) = retval.get_mut(&subnew.new_id) {
                        v.push(*sub_id);
                    } else {
                        retval.insert(subnew.new_id, vec![*sub_id]);
                    }
                }
            }
        }

        retval
    }

    fn top_n (v: &[SubNew], n: usize) -> Vec<usize> {
        let mut indeces: Vec<usize> = (0..v.len()).collect();

        let nth = v.len() - n;
        indeces.select_nth_unstable_by(nth, |a,b| SubNew::compare(&v[*b], &v[*a]));

        let top = indeces[nth..].to_vec();
        top
    }

}

fn main() {
    let mut newsprovider = NewsProvider::new();
    newsprovider.AddSubscription(1, 5, 2, vec![String::from("radio"), String::from("television")]).unwrap();
    newsprovider.AddSubscription(2, 7, 3, vec![String::from("cable")]).unwrap();
    newsprovider.NewsReceived(10, 100f32, 4, vec![String::from("television")]).unwrap();
    newsprovider.NewsReceived(11, 100f32, 5, vec![String::from("television"), String::from("cable")]).unwrap();
    newsprovider.NewsReceived(12, 150f32, 7, vec![String::from("radio"), String::from("streaming")]).unwrap();
    let published = newsprovider.Publish(200f32, 100f32);

    println!("{:?}", published);

    let mut newsprovider_2 = NewsProvider::new();
    newsprovider_2.AddSubscription(1, 5, 2, vec![String::from("technology")]).unwrap();
    newsprovider_2.AddSubscription(2, 5, 2, vec![String::from("technology"),  String::from("sport")]).unwrap();
    newsprovider_2.AddSubscription(3, 1, 100, vec![String::from("sport")]).unwrap();
    newsprovider_2.NewsReceived(1, 10f32, 4, vec![String::from("sport")]).unwrap();
    newsprovider_2.NewsReceived(2, 20f32, 4, vec![String::from("technology")]).unwrap();
    newsprovider_2.NewsReceived(3, 30f32, 5, vec![String::from("sport")]).unwrap();
    newsprovider_2.NewsReceived(4, 40f32, 5, vec![String::from("technology")]).unwrap();
    newsprovider_2.NewsReceived(5, 50f32, 6, vec![String::from("sport"), String::from("technology")]).unwrap();
    newsprovider_2.NewsReceived(6, 1003f32, 5, vec![String::from("technology")]).unwrap();
    newsprovider_2.NewsReceived(7, 1004f32, 5, vec![String::from("technology"), String::from("sport")]).unwrap();
    let published_2 = newsprovider_2.Publish(1020f32, 1000f32);

    println!("{:?}", published_2);
}
