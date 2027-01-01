// SPDX-License-Identifier: CECILL-2.1
use crate::{Options, Report, analyze};
use std::{
    fs::File,
    io::{self, BufReader, Read},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

pub enum Outcome {
    Report(Box<Report>),
    Cancelled,
    Failed(String),
}
pub struct Job {
    receiver: Receiver<Outcome>,
    cancel: Arc<AtomicBool>,
}
impl Job {
    pub fn spawn(path: PathBuf, options: Options) -> io::Result<Self> {
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        thread::Builder::new().name("fec-analysis".into()).spawn(move || {
            let result=std::panic::catch_unwind(|| {
                let file=File::open(&path).map_err(|e|format!("Impossible de lire ce fichier : {e}"))?;
                let reader=Cancelable {inner:file,cancel:stop.clone()};
                let report=analyze(BufReader::new(reader),&path.to_string_lossy(),&options);
                Ok::<_,String>(report)
            });
            let outcome=if stop.load(Ordering::Acquire) {Outcome::Cancelled} else {
                match result {
                    Ok(Ok(report))=>Outcome::Report(Box::new(report)),
                    Ok(Err(message))=>Outcome::Failed(message),
                    Err(_)=>Outcome::Failed("L’analyse a été interrompue par une erreur interne. Aucun résultat n’est validé.".into()),
                }
            };
            let _=sender.send(outcome);
        })?;
        Ok(Self { receiver, cancel })
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    pub fn poll(&self) -> Option<Outcome> {
        match self.receiver.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Outcome::Failed(
                "Le traitement s’est arrêté sans résultat.".into(),
            )),
        }
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}
struct Cancelable<R> {
    inner: R,
    cancel: Arc<AtomicBool>,
}
impl<R: Read> Read for Cancelable<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.cancel.load(Ordering::Acquire) {
            // Do not use Interrupted: BufReader may retry it, preventing cancellation.
            return Err(io::Error::other("Analyse annulée"));
        }
        self.inner.read(buf)
    }
}
