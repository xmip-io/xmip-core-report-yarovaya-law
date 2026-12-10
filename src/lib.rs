#![forbid(unsafe_code)]
//! Russia's Yarovaya Law, Federal Law No. 374-FZ of 2016-07-06, as it
//! stands in the laws it amended: Article 64 of Federal Law No. 126-FZ on
//! Communications, Article 10.1 of Federal Law No. 149-FZ on Information,
//! and Article 6 of Federal Law No. 144-FZ on operative-search activity,
//! the legal basis of SORM; with Article 18(5) of Federal Law No. 152-FZ on
//! personal data (ADR-0072, amendment 2026-12-09).
//!
//! A communications operator stores in Russia what its users send, the
//! facts of it three years and the content up to six months, hands what it
//! knows of them to the authorized bodies, and fits its network to the
//! security services' equipment, keeping their methods secret (126-FZ,
//! Article 64, points 1, 1.1 and 2; from 2027-03-01, by Federal Law No.
//! 210-FZ of 2026-06-26, the protection of what it transmits too). An
//! organizer of the dissemination of information on the internet — anyone
//! running a system or program that receives, transmits or processes
//! users' electronic messages, of any nationality — stores in Russia the
//! facts of them three years since 2026-01-01 (Federal Law No. 41-FZ of
//! 2025-04-01) and the content up to six months, hands them to the
//! operative-search and state security bodies, and gives the Federal
//! Security Service what it needs to decode messages it encrypts (149-FZ,
//! Article 10.1, points 3, 3.1 and 4.1). A Russian citizen's personal data
//! is recorded and stored only in databases in Russia (152-FZ, Article
//! 18(5), as worded by Federal Law No. 23-FZ, since 2025-07-01). The texts
//! were read in a consolidated mirror; the official portal was not reached.
//!
//! Its duties fall on operators and organizers, never on the installation;
//! what the Quest probes is the installation's exposure, through
//! xmip-core-report-exposure's four exposure requirements, each cited here, and the
//! wire.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// The Yarovaya Law, as it stands in the laws it amended.
#[derive(Clone, Copy, Debug)]
pub struct YarovayaLaw;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "126-FZ, Article 64(1) and (1.1); 149-FZ, Article 10.1(3) and (3.1); 152-FZ, \
                   Article 18(5)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "149-FZ, Article 10.1(4.1)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "126-FZ, Article 64(2); 144-FZ, Article 6",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "149-FZ, Article 10.1(1) and (4)",
    },
    &EncryptionInTransit {
        citation: "126-FZ, Article 64(2); 144-FZ, Article 6",
    },
];

impl Regulation for YarovayaLaw {
    fn name(&self) -> &'static str {
        "Yarovaya Law"
    }

    fn title(&self) -> &'static str {
        "Russia's Federal Law No. 374-FZ of 2016-07-06, the Yarovaya Law, in Federal Laws No. \
         126-FZ, 149-FZ and 144-FZ, with Federal Law No. 152-FZ, Article 18(5)"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
