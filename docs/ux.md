# ux.md : comment l'application se comporte

> **Version 0.1, 17 décembre 2026.** À lire avant toute modification d'un écran iOS ou Android.
> Ce fichier dit *comment ça se comporte* ; [`ui.md`](ui.md) dit *à quoi ça ressemble*.

## Comment lire ce fichier

Mêmes étiquettes que dans `ui.md` : **[Décidé]**, **[Proposé]**, **[À trancher]**.

Si un cas n'est pas couvert : ne pas inventer. Poser la question à Louise, puis ajouter la règle ici.

---

## 1. Les principes

1. **[Proposé] Le même geste donne le même résultat partout.**
2. **[Proposé] On ne fait pas perdre sa place à l'utilisateur.** Regarder un détail ne fait pas
   perdre la liste, ses filtres ni sa position.
3. **[Proposé] Rien d'irréversible ne part au premier toucher.** Un paiement envoyé ne revient pas.
4. **[Proposé] On montre avant de demander.** Montant, destinataire et frais sont visibles avant la
   confirmation, jamais après.
5. **[Proposé] Les deux applications se comportent pareil**, chacune avec les gestes de sa
   plateforme.

---

## 2. Écran, feuille, alerte ou sur place ?

| Forme | Quand |
|---|---|
| **Écran poussé** | Un objet riche qu'on lit : un compte, une transaction, un groupe |
| **Feuille** | Une tâche courte qu'on enchaîne : envoyer, recevoir, scanner |
| **Alerte** | Une décision courte qui bloque la suite |
| **Sur place** | Un réglage, une ligne qui se déplie |

- **[Proposé]** Jamais une alerte pour afficher un détail ou un formulaire long.
- **[Proposé]** Une feuille se ferme par le geste de la plateforme. Si elle contient une saisie,
  la fermer demande confirmation.

---

## 3. L'ordre des actions

- **[Proposé]** Annuler à gauche, l'action principale à droite. Une seule action principale par
  écran, en `solid`.
- **[Proposé]** Le bouton d'une confirmation reprend le verbe de l'action (« Envoyer 40 unités »),
  jamais « OK » ou « Oui ».
- **[Proposé]** Dans une feuille dont le contenu défile, les boutons restent collés en bas.

---

## 4. Envoyer de l'argent

C'est l'action la plus grave de l'application. Elle suit toujours le même chemin :

1. **Saisir** le destinataire et le montant.
2. **Relire** un récapitulatif : montant, unité, destinataire, frais et total.
3. **Confirmer** par la biométrie ou le code du téléphone.
4. **Suivre** l'état : en cours, puis validé.

- **[Proposé]** Une adresse collée ou scannée est montrée en entier avant l'envoi, début et fin
  mis en valeur.
- **[Proposé]** Un premier envoi vers un destinataire inconnu le signale.
- **[Proposé]** On choisit le destinataire en scannant son QR code, en collant son lien `sway:` ou
  dans ses contacts. Il n'y a pas d'annuaire : les noms des contacts restent dans le téléphone.
- **[Proposé]** Après un envoi vers une adresse sans nom, on propose de l'enregistrer comme contact.
- **[Proposé]** Un bouton bloqué dit pourquoi et quoi faire, avant qu'on touche. Un bouton grisé sans
  explication est interdit.

---

## 5. Les actions qu'on ne peut pas défaire

- **[Proposé]** Envoyer un paiement : récapitulatif puis biométrie (section 4).
- **[Proposé]** Retirer son wallet de ce téléphone : zone de danger en bas des réglages, bouton
  rouge effacé, double confirmation. L'application vérifie d'abord que l'utilisateur a au moins deux
  preuves de récupération, et l'en empêche sinon.
- **[Proposé]** La double confirmation, ce sont deux gestes : saisir un mot demandé, puis une
  dernière confirmation qui rappelle ce qui sera perdu.

---

## 6. Sécurité et récupération

- **[Proposé]** L'application ne demande la phrase secrète que dans le parcours de récupération,
  jamais ailleurs.
- **[Proposé]** L'écran qui affiche la phrase secrète empêche les captures et se masque en arrière-plan.
- **[Proposé]** L'application le répète au bon moment : personne, pas même l'équipe du projet, ne
  demandera jamais votre phrase secrète.
- **[Proposé]** À l'inscription, l'application propose d'enregistrer au moins deux preuves, et
  demande de le faire avant de détenir des sommes importantes.
- **[Proposé]** Participer à la sécurité du réseau est un choix explicite, désactivable dans les
  réglages, qui montre la batterie et les données utilisées.

---

## 7. Dire ce qui s'est passé

| Situation | Retour |
|---|---|
| L'action a réussi et l'écran a changé | rien de plus |
| L'action a réussi mais rien ne le montre | toast |
| Le formulaire a été refusé | message sous les champs, au-dessus du bouton |
| Le chargement a échoué | état d'erreur à la place du contenu, avec comment réessayer |
| L'action est impossible | explication à côté du bouton, avant le toucher |

- **[Proposé]** Un message d'erreur dit ce qui s'est passé et quoi faire, dans les mots de
  l'utilisateur. Jamais un code, jamais « Une erreur est survenue ».
- **[Proposé]** Une transaction en attente reste visible tant qu'elle n'est pas validée.

---

## 8. Le réseau social

- **[Décidé]** Quatre sortes de publications : photo avec légende, vidéo avec légende, sweet (texte
  de 140 caractères, photo facultative) et story (24 heures).
- **[Décidé]** Le fil montre les stories en haut, puis les photos, les vidéos en lecture
  automatique sans le son, et les sweets.
- **[Décidé]** Le profil a trois onglets : la grille (photos et couvertures des vidéos), les
  vidéos seules, et les sweets en liste.
- **[Proposé]** Les réglages (compte privé, demandes, participation au réseau) vivent dans les
  réglages, jamais sur le profil.
- **[Décidé]** Le profil montre la photo, le nom, le @ et la bio. On les modifie depuis
  « Modifier le profil ». Un profil privé vu par un inconnu ne montre que le @ et les 6 derniers
  caractères de l'adresse.
- **[Proposé]** Le propriétaire d'un compte privé retire un abonné d'un glissement dans sa liste
  d'abonnés, après confirmation. Le téléphone rechiffre alors tout le contenu privé avec une
  nouvelle clé de cercle.
- **[Proposé]** Un post privé ne se repartage pas et n'a pas de lien public : les boutons
  n'apparaissent pas.
- **[Décidé]** Un j'aime se donne avec le cœur ou d'un double tap sur le média. Le compteur est
  public, la liste de ceux qui aiment n'est visible que par l'auteur.
- **[Décidé]** Les commentaires s'ouvrent dans une feuille, du plus ancien au plus récent, avec le
  champ de saisie en bas.
- **[Proposé]** Toucher une vidéo l'ouvre en plein écran avec le son, comme un reel : on fait
  défiler les vidéos suivantes vers le haut, un tap met en pause, un double tap aime.
- **[Décidé]** Aucune recommandation de comptes : ni « comptes à suivre », ni suggestions. On trouve
  quelqu'un en le cherchant, par son lien ou en le voyant passer.
- **[Proposé]** La recherche vit dans Découverte : par @, ou par nom pour les comptes publics.
- **[Proposé]** Publier ouvre directement la photothèque, filtrée sur les vidéos pour une vidéo et
  sur les photos pour une photo. L'appareil photo reste à un geste.
- **[Proposé]** Vérifier propose trois entrées : une photo ou une vidéo, un texte, un lien de post.
  Le verdict tient en une bannière (trouvé, proche, inconnu), suivie des posts correspondants.

---

## 9. Avant de livrer un écran

- [ ] J'ai choisi écran, feuille, alerte ou sur place avec le tableau de la section 2.
- [ ] Annuler est à gauche de l'action principale, qui est la seule en `solid`.
- [ ] Aucune action irréversible ne part au premier toucher.
- [ ] Montant, destinataire et frais sont visibles avant toute confirmation.
- [ ] Chargement, vide, erreur et hors ligne ont chacun leur état.
- [ ] Je n'ai restylé aucun composant qui existe déjà (`ui.md`, section 4).
- [ ] Tout fonctionne avec VoiceOver et TalkBack, en très grande taille de texte.
- [ ] Aucun texte en dur : tout passe par les traductions.
- [ ] J'ai reporté le changement sur l'autre plateforme.
- [ ] Si j'ai dû inventer une règle, je l'ai demandée puis écrite ici.

---

## Questions ouvertes

1. **Unité affichée** : comment s'appelle le jeton, et comment l'écrit-on dans l'interface ?
2. **Plafonds** : comment montrer les plafonds du lancement par paliers sans inquiéter ?

## Décisions prises

| Date | Décision |
|---|---|
| 17/12/2026 | Applications natives, mêmes comportements sur iOS et Android |
