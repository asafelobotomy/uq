//! The Convert rows (convert.rs): units and times at once, money from the day's rates.

use super::*;

impl Providers {
    /// The Convert rows for `query`. Rows that need no network are sent before this returns, so
    /// Enter right after typing copies the answer.
    pub(crate) async fn search_convert(
        self: &Arc<Self>,
        link: &Link,
        generation: u64,
        query: &str,
    ) {
        let (rates_on, twelve) = link
            .settings_rx()
            .borrow()
            .as_ref()
            .map_or((false, false), |s| {
                (s.privacy.currency_rates, !s.shell.clock_24h)
            });
        if let Some(row) = convert::timer_row(query, twelve) {
            return self.send_rows(generation, &[row]).await;
        }
        let place = convert::Place::here(twelve);
        if let Some(a) = convert::answer(query, &place) {
            return self.send_converted(generation, a).await;
        }
        let Some(ask) = convert::money::parse(query) else {
            return;
        };
        if !rates_on {
            return self.send_rows(generation, &[convert::rates_off()]).await;
        }
        let now = super::super::feeds::unix_now();
        let (table, fetch) = self.rates.at_hand(now);
        let had = table.is_some();
        if let Some(a) = table.and_then(|t| convert::money::answer(&ask, &t, &place.region)) {
            self.send_converted(generation, a).await;
        }
        if !fetch {
            if !had {
                self.send_rows(generation, &[convert::rates_missing()])
                    .await;
            }
            return;
        }
        let me = self.clone();
        tokio::spawn(async move {
            let got = tokio::select! {
                _ = me.stop.cancelled() => return,
                got = me.rates.fetch(now) => got,
            };
            // Typed further while the bank answered: that query is the one to answer.
            let (generation, query) = {
                let st = lock(&me.state);
                (st.generation, st.query.clone())
            };
            let Some(ask) = convert::money::parse(&query) else {
                return;
            };
            match got {
                Ok(t) => {
                    if let Some(a) = convert::money::answer(&ask, &t, &place.region) {
                        me.send_converted(generation, a).await;
                    }
                }
                Err(e) => {
                    me.log_once("exchange rates", e);
                    if !had {
                        me.send_rows(generation, &[convert::rates_missing()]).await;
                    }
                }
            }
        });
    }

    /// Show an answer and remember it for `Activate`, while `generation` is the newest.
    async fn send_converted(&self, generation: u64, answer: convert::Answer) {
        let items = convert::items(&answer);
        {
            let mut st = lock(&self.state);
            if st.generation != generation {
                return;
            }
            st.converted = answer.rows;
        }
        self.send_rows(generation, &items).await;
    }

    async fn send_rows(&self, generation: u64, items: &[ProviderItem]) {
        let timer = items.first().is_some_and(|i| i.id == convert::TIMER_ROW);
        let name = if timer { "Timer" } else { convert::NAME };
        let ev = results_event(generation, convert::PROVIDER, name, "builtin", items);
        let _ = self.tx.send(ev).await;
    }
}
