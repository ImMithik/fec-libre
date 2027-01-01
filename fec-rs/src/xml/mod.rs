// SPDX-License-Identifier: CECILL-2.1
//! Validates against the four unmodified, embedded DGFiP schemas. No external resolution.
mod content;
mod diagnostics;
mod encoding;
mod totals;
use crate::{Options, Profile, Report, Severity};
use std::io::Read;
use uppsala::{Document, NodeId, Parser, XsdValidator};
pub const MAX_XML_BYTES: u64 = 64 * 1024 * 1024;
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
pub fn schema(profile: Profile) -> (&'static str, &'static [u8]) {
    match profile {
        Profile::BIC => (
            "formatA47A-I-VII-1.xsd",
            include_bytes!("../../schemas/formatA47A-I-VII-1.xsd"),
        ),
        Profile::COM => (
            "formatA47A-I-VIII-3.xsd",
            include_bytes!("../../schemas/formatA47A-I-VIII-3.xsd"),
        ),
        Profile::BAT => (
            "formatA47A-I-VIII-5.xsd",
            include_bytes!("../../schemas/formatA47A-I-VIII-5.xsd"),
        ),
        Profile::BNCT => (
            "formatA47A-I-VIII-7.xsd",
            include_bytes!("../../schemas/formatA47A-I-VIII-7.xsd"),
        ),
    }
}
pub fn analyze(reader: impl Read, name: &str, options: &Options) -> Report {
    let mut report = Report::new(name, options);
    report.format = "xml".into();
    report.rule_set = "xml-contenu-coherence-0.4.1".into();
    report.scope = "FEC XML : validation des quatre schémas historiques embarqués et contrôles d’équilibre par écriture, de chronologie par journal et de lettrage. Projet indépendant, sans attestation de conformité fiscale ni validation DGFiP.".into();
    let (schema_name, schema_bytes) = schema(options.profile);
    report.xml_schema = Some(schema_name.into());
    let mut bytes = Vec::new();
    if let Err(e) = reader.take(MAX_XML_BYTES + 1).read_to_end(&mut bytes) {
        report.incomplete("INPUT_READ", None, format!("Lecture XML interrompue : {e}"));
        return report.finish();
    }
    if bytes.len() as u64 > MAX_XML_BYTES {
        report.incomplete(
            "XML_SIZE_LIMIT",
            None,
            "Ce fichier dépasse la limite XML de 64 Mio. L’analyse n’a pas été effectuée.",
        );
        return report.finish();
    }
    let (text, encoding_name) = match encoding::decode(&bytes) {
        Ok(v) => v,
        Err(e) => {
            report.incomplete("XML_ENCODING", None, e);
            return report.finish();
        }
    };
    report.xml_encoding = Some(encoding_name);
    // XML 1.0 line-ending normalization also keeps diagnostic line numbers consistent.
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let parser = Parser::new().with_forbid_dtd(true).with_max_depth(64);
    let doc = match parser.parse(&text) {
        Ok(doc) => doc,
        Err(e) => {
            let line = match &e {
                uppsala::XmlError::Parse(e) => Some(e.line as u64),
                uppsala::XmlError::WellFormedness(e) => Some(e.line as u64),
                uppsala::XmlError::Namespace(e) => Some(e.line as u64),
                _ => None,
            };
            report.incomplete(
                "XML_PARSE",
                line,
                format!("XML illisible ou non autorisé (les DTD sont refusées) : {e}"),
            );
            return report.finish();
        }
    };
    crate::text::check_filename(name, &mut report);
    if !report.analysis_complete {
        return report.finish();
    }
    let root = doc.document_element().expect("parsed XML has a root");
    if !named(&doc, root, "comptabilite") {
        report.add(
            "XML_ROOT",
            Severity::Error,
            Some(doc.node_line(root) as u64),
            None,
            "La racine attendue est <comptabilite>, sans espace de noms.",
        );
        return report.finish();
    }
    if let Some(element) = doc.element(root) {
        for attr in &element.attributes {
            if attr.name.namespace_uri.as_deref() == Some(XSI)
                && attr.name.local_name == "noNamespaceSchemaLocation"
            {
                let basename = attr.value.rsplit(['/', '\\']).next().unwrap_or(&attr.value);
                if basename != schema_name {
                    report.add("XML_SCHEMA_HINT", Severity::Warning, Some(doc.node_line(root) as u64), None,
                        format!("Le fichier indique {} ; le profil choisi utilise {schema_name}. Vérifiez le profil comptable. Aucun schéma externe n’est chargé.", attr.value));
                }
            }
        }
    }
    let (schema_text, _) = encoding::decode(schema_bytes).expect("embedded schema encoding");
    let compiled = parser
        .parse(&schema_text)
        .and_then(|d| XsdValidator::from_schema(&d));
    let validator = match compiled {
        Ok(v) => v,
        Err(e) => {
            report.incomplete(
                "XML_SCHEMA_INTERNAL",
                None,
                format!("Impossible de charger le schéma intégré : {e}"),
            );
            return report.finish();
        }
    };
    let errors = validator.validate(&doc);
    let schema_valid = errors.is_empty();
    diagnostics::append(&text, errors, schema_name, &mut report);
    totals::collect(&doc, root, schema_valid, options, &text, &mut report);
    report.finish()
}
pub(super) fn named(doc: &Document<'_>, node: NodeId, name: &str) -> bool {
    doc.element(node).is_some_and(|e| {
        e.name.local_name == name && e.name.namespace_uri.as_deref().is_none_or(str::is_empty)
    })
}
pub(super) fn children<'d>(
    doc: &'d Document<'_>,
    parent: NodeId,
    name: &'d str,
) -> impl Iterator<Item = NodeId> + 'd {
    doc.children_iter(parent)
        .filter(move |&n| named(doc, n, name))
}
