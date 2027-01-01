# Comparaison XML avec les scripts historiques

96 cas fictifs exécutés ; 94 verdicts acceptation/rejet identiques. Les alertes et leur nombre sont comparés séparément dans results.json.

Les deux différences de verdict sont BIC_desequilibre et COM_desequilibre : le contrôle ajouté ENTRY_UNBALANCED rejette ces fichiers acceptés par le moteur historique. Les contrôles de contenu ajoutés concordent sur les cas de ce corpus.

Les moteurs trt_xml.pl et trt_txt.pl sont inchangés. Le banc initialise SQLite comme init.pl, fournit le profil et lance xmllint puis les deux scripts. Batch.pm neutralise la boîte modale et la pause ; il capture le texte du rapport au lieu de dessiner le PDF, incompatible avec la version PDF::Table installée. Le calcul original du verdict dans faire_pdf() est exécuté. Ce n’est pas un essai de l’interface complète ni de l’archive binaire officielle.

| Cas | Historique | Rust | Codes Rust |
|---|---|---|---|
| BIC_reference | accepted | no_errors_detected |  |
| BIC_JournalCode_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_JournalLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_EcritureNum_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_EcritureLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_PieceRef_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_CompteLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BIC_PieceRef_espaces | rejected | errors_detected | VALUE_REQUIRED |
| BIC_PieceRef_cdata | rejected | errors_detected | VALUE_REQUIRED |
| BIC_optionnels_vides | accepted | no_errors_detected |  |
| BIC_devise_texte | rejected | errors_detected | AMOUNT_INVALID |
| BIC_devise_infini | rejected | errors_detected | AMOUNT_INVALID |
| BIC_devise_decimal | accepted | no_errors_detected |  |
| BIC_devise_exposant | accepted | no_errors_detected |  |
| BIC_devise_virgule | accepted | no_errors_detected |  |
| BIC_montants_nuls | accepted | no_errors_detected | DEBIT_CREDIT |
| BIC_montant_sens | accepted | no_errors_detected |  |
| BIC_montant_exposant | accepted | no_errors_detected |  |
| BIC_montant_infini | rejected | errors_detected | XML_NON_FINITE |
| BIC_date_impossible | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BIC_date_vide | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BIC_compte_prefixe | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BIC_desequilibre | accepted | errors_detected | ENTRY_UNBALANCED |
| BIC_validation_anterieure | accepted | no_errors_detected | VALIDATION_BEFORE_ENTRY |
| COM_reference | accepted | no_errors_detected |  |
| COM_JournalCode_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_JournalLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_EcritureNum_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_EcritureLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_PieceRef_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_CompteLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| COM_PieceRef_espaces | rejected | errors_detected | VALUE_REQUIRED |
| COM_PieceRef_cdata | rejected | errors_detected | VALUE_REQUIRED |
| COM_optionnels_vides | accepted | no_errors_detected |  |
| COM_devise_texte | rejected | errors_detected | AMOUNT_INVALID |
| COM_devise_infini | rejected | errors_detected | AMOUNT_INVALID |
| COM_devise_decimal | accepted | no_errors_detected |  |
| COM_devise_exposant | accepted | no_errors_detected |  |
| COM_devise_virgule | accepted | no_errors_detected |  |
| COM_montants_nuls | accepted | no_errors_detected | DEBIT_CREDIT |
| COM_montant_sens | accepted | no_errors_detected |  |
| COM_montant_exposant | accepted | no_errors_detected |  |
| COM_montant_infini | rejected | errors_detected | XML_NON_FINITE |
| COM_date_impossible | rejected_by_xsd | errors_detected | XML_SCHEMA |
| COM_date_vide | rejected_by_xsd | errors_detected | XML_SCHEMA |
| COM_compte_prefixe | rejected_by_xsd | errors_detected | XML_SCHEMA |
| COM_desequilibre | accepted | errors_detected | ENTRY_UNBALANCED |
| COM_validation_anterieure | accepted | no_errors_detected | VALIDATION_BEFORE_ENTRY |
| BAT_reference | accepted | no_errors_detected |  |
| BAT_JournalCode_vide | accepted | no_errors_detected |  |
| BAT_JournalLib_vide | accepted | no_errors_detected |  |
| BAT_EcritureNum_vide | rejected | errors_detected | VALUE_REQUIRED |
| BAT_EcritureLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BAT_PieceRef_vide | rejected | errors_detected | VALUE_REQUIRED |
| BAT_CompteLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BAT_PieceRef_espaces | rejected | errors_detected | VALUE_REQUIRED |
| BAT_PieceRef_cdata | rejected | errors_detected | VALUE_REQUIRED |
| BAT_optionnels_vides | accepted | no_errors_detected |  |
| BAT_devise_texte | rejected | errors_detected | AMOUNT_INVALID |
| BAT_devise_infini | rejected | errors_detected | AMOUNT_INVALID |
| BAT_devise_decimal | accepted | no_errors_detected |  |
| BAT_devise_exposant | accepted | no_errors_detected |  |
| BAT_devise_virgule | accepted | no_errors_detected |  |
| BAT_montants_nuls | accepted | no_errors_detected | DEBIT_CREDIT |
| BAT_montant_sens | accepted | no_errors_detected |  |
| BAT_montant_exposant | accepted | no_errors_detected |  |
| BAT_montant_infini | rejected | errors_detected | XML_NON_FINITE |
| BAT_date_impossible | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BAT_date_vide | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BAT_compte_prefixe | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BAT_desequilibre | accepted | no_errors_detected | ENTRY_UNBALANCED |
| BAT_validation_anterieure | accepted | no_errors_detected | VALIDATION_BEFORE_ENTRY |
| BNCT_reference | accepted | no_errors_detected |  |
| BNCT_JournalCode_vide | accepted | no_errors_detected |  |
| BNCT_JournalLib_vide | accepted | no_errors_detected |  |
| BNCT_EcritureNum_vide | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_EcritureLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_PieceRef_vide | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_CompteLib_vide | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_PieceRef_espaces | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_PieceRef_cdata | rejected | errors_detected | VALUE_REQUIRED |
| BNCT_optionnels_vides | accepted | no_errors_detected |  |
| BNCT_devise_texte | rejected | errors_detected | AMOUNT_INVALID |
| BNCT_devise_infini | rejected | errors_detected | AMOUNT_INVALID |
| BNCT_devise_decimal | accepted | no_errors_detected |  |
| BNCT_devise_exposant | accepted | no_errors_detected |  |
| BNCT_devise_virgule | accepted | no_errors_detected |  |
| BNCT_montants_nuls | accepted | no_errors_detected | DEBIT_CREDIT |
| BNCT_montant_sens | accepted | no_errors_detected |  |
| BNCT_montant_exposant | accepted | no_errors_detected |  |
| BNCT_montant_infini | rejected | errors_detected | XML_NON_FINITE |
| BNCT_date_impossible | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BNCT_date_vide | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BNCT_compte_prefixe | rejected_by_xsd | errors_detected | XML_SCHEMA |
| BNCT_desequilibre | accepted | no_errors_detected | ENTRY_UNBALANCED |
| BNCT_validation_anterieure | accepted | no_errors_detected | VALIDATION_BEFORE_ENTRY |
