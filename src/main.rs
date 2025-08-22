use std::{collections::HashMap, error::Error, fs::File, io::{self, BufReader}, sync::{Arc, Mutex, RwLock}};

mod tx_row;
use rayon::prelude::*;
use tx_row::TxRow;
use itertools::Itertools;

use crate::output::TxOutputRow;

mod output;

mod serde_shared_logic;

fn main() -> Result<(), Box<dyn Error>> {
    let tsv_file_1 = File::open("data/tr1.tsv")?;
    let tsv_file_2 = File::open("data/tr2.tsv")?;
    let tsv_file_3 = File::open("data/out1.tsv")?;
    let tsv_file_4 = File::open("data/out2.tsv")?;
    let reader1 = BufReader::new(tsv_file_1);
    let reader2 = BufReader::new(tsv_file_2);
    let reader3 = BufReader::new(tsv_file_3);
    let reader4 = BufReader::new(tsv_file_4);

    println!("Let's start the balance change computation...");
    println!("Loading transactions and outputs from TSV files...");
    let list1 = load_transactions_from_csv(reader1)?;
    let list2 = load_transactions_from_csv(reader2)?;

    let outputs1 = load_outputs_from_csv(reader3)?;
    let outputs2 = load_outputs_from_csv(reader4)?;

    let mut list = [list1, list2].concat();
    let outputs = [outputs1, outputs2].concat();

    println!("Loaded {} transactions and {} outputs", list.len(), outputs.len());
    associate_outputs_to_transactions(&mut list, outputs);

    println!("Associating outputs to transactions...");
    let balances = map_address_balances(list);

    println!("Computed balances for {} addresses", balances.len());
    let filter = balances.into_par_iter().filter(|(_, balance)| {
        *balance > 46800000000 && *balance < 47000000000
    }).collect::<Vec<(String, u64)>>();

    println!("The address of our Czech Ministry of the Interior is:");
    for (address, balance) in &filter {
        println!("Address: {}, Balance: {}", address, balance);
    }

    Ok(())
}

fn load_outputs_from_csv<R: io::Read>(reader: R) -> Result<Vec<TxOutputRow>, Box<dyn Error>> {
    let mut csv_reader = csv::ReaderBuilder::new().delimiter(b'\t')
        .has_headers(true)
        .from_reader(reader);

    let outputs: Vec<output::TxOutputRow> = csv_reader.deserialize().filter_map(Result::ok).collect();

    Ok(outputs)
}

fn load_transactions_from_csv<R: io::Read>(reader: R) -> Result<Vec<TxRow>, Box<dyn Error>> {
    let mut csv_reader = csv::ReaderBuilder::new().delimiter(b'\t')
        .has_headers(true)
        .from_reader(reader);

    let transactions: Vec<TxRow> = csv_reader.deserialize().filter_map(Result::ok).collect();

    Ok(transactions)
}

fn associate_outputs_to_transactions(transactions: &mut Vec<TxRow>, outputs: Vec<TxOutputRow>) {
    let o = Arc::new(RwLock::new(outputs.into_iter().into_group_map_by(|a| a.transaction_hash.clone())));

    transactions.into_par_iter().for_each(|tx| {
        if let Some(tx_outputs) = o.read().unwrap().get(&tx.hash) {
            tx.outputs.borrow_mut().extend(tx_outputs.clone());
        }
    });
}

fn map_address_balances(transactions: Vec<TxRow>) -> HashMap<String, u64> {
    let balances: Arc<Mutex<HashMap<String, u64>>> = Arc::new(Mutex::new(HashMap::new()));

    let utxos = transactions.into_iter().flat_map(|tx| tx.outputs.into_inner());

    utxos.par_bridge().for_each(|output| {
        let mut balances_lock = balances.lock().unwrap();
        let entry = balances_lock.entry(output.recipient).or_insert(0);
        *entry += output.value;
    });

    Arc::try_unwrap(balances).unwrap().into_inner().unwrap()
}