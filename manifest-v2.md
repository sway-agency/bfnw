# Manifeste

*Version de travail, 16 décembre 2026*

## Pourquoi maintenant

Cette semaine, des démonstrations publiées en ligne ont montré une IA grand public, GPT-6.3 Astra, deviner le code d'un téléphone à partir d'une vidéo, reconstituer des documents passés à la broyeuse et retrouver un texte manuscrit sans voir la feuille. Ces démonstrations restent à confirmer par des tests indépendants. Mais la direction est claire : des gestes que nous pensions privés ne le sont plus forcément.

Le 2 décembre, la NSA a appelé à accélérer dès maintenant le passage à la cryptographie post-quantique, après des découvertes faites par des laboratoires d'IA. En octobre, une série de cyberattaques a touché des entreprises et des infrastructures dans le monde entier.

Nos signatures, nos documents, nos images, nos échanges : tout ce qui servait de preuve devient plus facile à imiter. Quand plus rien ne prouve rien, la confiance disparaît, et avec elle la capacité à commercer, à débattre et à décider ensemble.

Nous pouvons subir ce changement, ou construire les outils qui permettent d'y vivre librement. Nous choisissons de construire.

## Ce que nous voulons

Une infrastructure de confiance qui appartient à ceux qui l'utilisent et qui tourne sur l'appareil que presque tout le monde a déjà : son téléphone.

Elle doit permettre à chacun de :

- prouver qu'une information vient bien de sa source et n'a pas été modifiée ;
- échanger de la valeur, des biens et des services ;
- créer une entreprise, épargner et investir ;
- publier et utiliser des applications qui ne dépendent pas d'un seul hébergeur ;
- participer aux décisions qui le concernent ;
- garder la maîtrise de ses données.

## Pourquoi une blockchain

Une blockchain permet à des personnes qui ne se connaissent pas de partager un registre commun, sans devoir faire confiance à un acteur unique pour le tenir. Chacun peut vérifier, et personne ne peut réécrire l'histoire seul.

Elle a aussi des limites. Elle prouve qui a publié une information et quand, pas que cette information est vraie. Et ce qu'on y inscrit y reste. C'est pourquoi aucune donnée personnelle n'y sera écrite : seulement des preuves.

**Des preuves, pas des apparences.** Une IA peut imiter un visage, une voix, une vidéo ou un document. Elle ne peut pas produire une signature cryptographique solide sans en posséder la clé. La sécurité du réseau ne reposera donc jamais sur ce qui a l'air vrai, seulement sur ce qui se vérifie : les mathématiques, la cryptographie et la physique des composants. Et comme aucun algorithme n'est éternel, chacun devra pouvoir être remplacé sans reconstruire le réseau.

Bitcoin a montré que ce modèle pouvait fonctionner. Mais participer à sa sécurité demande aujourd'hui du matériel spécialisé, et l'usage des cryptomonnaies est dominé par la spéculation. Nous voulons un réseau conçu autrement :

- **Léger :** un smartphone ordinaire suffit pour participer, sans course à la puissance de calcul.
- **Sobre :** la sécurité du réseau ne repose pas sur le gaspillage d'énergie.
- **Durable :** la cryptographie post-quantique est prévue dès le départ.
- **Utile :** le jeton est une monnaie faite pour circuler, pas un pari sur son cours.

## Le réseau

**Une application, un téléphone, autant de comptes que nécessaire.** On rejoint le réseau en installant une application mobile depuis l'App Store ou Google Play. Elle est à la fois le client, qui permet d'utiliser le réseau, et un nœud, qui aide à le faire fonctionner. Le wallet réunit tous les comptes d'une personne, par exemple pour ses dépenses, son épargne et son entreprise. Il n'est actif que sur un seul téléphone à la fois.

**Un compte n'est pas une personne.** Avoir plusieurs comptes est normal et ne donne aucun pouvoir supplémentaire. Le droit de vote n'est pas attaché à un compte, mais à l'appartenance à un groupe. Payer, épargner et entreprendre ne demandent aucune preuve d'identité au réseau. Aucune donnée biométrique ne quitte le téléphone.

**La vie privée par défaut.** Une adresse sans nom ne suffit pas à protéger quelqu'un : il suffit de la relier une fois à une personne pour lire tout son historique. Les montants doivent donc être cachés, et les comptes d'une même personne impossibles à relier entre eux.

**Un web hébergé par ses utilisateurs.** Le réseau exécute des programmes et distribue les fichiers entre ses participants. Chacun peut publier un site ou une application web que tout le monde peut ouvrir depuis son téléphone.

**Une sécurité sans course à la puissance.** Le réseau n'utilise pas la preuve de travail de Bitcoin, et chaque appareil y a le même poids, quelle que soit la fortune de son propriétaire. Nous avons choisi le tirage au sort : à chaque étape, quelques centaines d'appareils disponibles, désignés au hasard, vérifient ensemble les opérations.

**À chaque appareil son rôle.** Téléphones, ordinateurs et serveurs font tourner le réseau ensemble. Les ordinateurs et les serveurs font le travail lourd : stocker, transmettre, préparer. Les téléphones font un travail court et décisif : vérifier et signer. Aucune opération n'est validée sans une part minimale de téléphones.

**Un téléphone reste un téléphone.** Participer à la sécurité est un choix, activé par l'utilisateur et désactivable à tout moment. Par défaut, le téléphone n'y participe que lorsqu'il est en charge et connecté au Wi-Fi.

**Des fermes de téléphones perdantes, sans surveiller personne.** Nous n'utiliserons ni la localisation, ni l'analyse des dépenses pour repérer les tricheurs : ce serait construire l'outil de surveillance que nous refusons. Nous rendons plutôt la triche lente, chère et inutile :

- un nouveau wallet attend avant de pouvoir vérifier, et le nombre d'entrées par jour est limité ;
- chacun dépose une petite caution, identique pour tous, perdue en cas de triche ;
- plus les tricheurs agissent en nombre au même moment, plus la sanction est lourde.

## Changer de téléphone sans rien perdre

Un téléphone se remplace, se casse, se perd ou se vole. Le wallet appartient à la personne, pas à l'appareil. Au quotidien, on l'ouvre avec son visage ou son empreinte. La biométrie reste sur le téléphone et n'est jamais envoyée au réseau.

**Zéro confiance.** Personne ne peut débloquer un wallet sur demande : ni un proche, ni un support client, ni nous, ni un vote. Qui n'a pas ce pouvoir ne peut être ni trompé, ni forcé. Seules comptent les preuves que détient le propriétaire :

- **L'ancien téléphone :** les deux appareils côte à côte, le transfert se fait directement.
- **La sauvegarde de l'appareil :** celle d'iCloud, de Google ou d'un gestionnaire de mots de passe. Elle est chiffrée, et ceux qui la stockent ne peuvent pas la lire.
- **La phrase secrète :** une suite de mots courants, tirée au hasard par l'application et gardée où l'on veut, même sur papier.
- **L'identité post-quantique :** une clé unique conservée sur un second appareil ou une clé de sécurité physique.
- **Le secret personnel :** une information choisie par le propriétaire, connue de lui seul et jamais publiée sur le réseau.

**Deux preuves pour récupérer.** Il faut toujours deux preuves différentes, conservées à des endroits différents. Pirater un compte, voler un téléphone ou trouver un papier ne suffit pas.

**Le temps comme protection.** Après une récupération, les gros transferts sont bloqués pendant 48 heures et l'ancien téléphone reçoit une alerte. Celui qui n'a plus que sa phrase secrète peut encore récupérer son wallet, mais après 30 jours d'attente et d'alertes. Annuler une récupération demande aussi deux preuves, pour qu'un voleur ne puisse pas bloquer le propriétaire.

**Un seul téléphone actif.** Activer son wallet sur un nouveau téléphone le désactive sur l'ancien. On transfère son wallet, on ne le copie pas : une personne qui change dix fois de téléphone garde les mêmes droits, sans jamais les multiplier.

**Des clés post-quantiques dès le premier jour.** Chaque téléphone crée sa propre clé de signature, conçue pour résister aux ordinateurs quantiques et protégée par sa puce de sécurité quand elle le permet. Cette clé ne quitte jamais l'appareil. Changer de téléphone, c'est autoriser une nouvelle clé et révoquer l'ancienne.

**Aucune porte dérobée, même pour de bonnes raisons.** Un wallet inactif reste à son propriétaire, que ce soit pendant un mois ou pendant vingt ans. Le réseau ne déclare personne mort, ne désigne aucun héritier et ne transfère rien de lui-même. Chacun prépare sa succession comme il le souhaite, en dehors du réseau et dans le respect de la loi.

**La liberté a une contrepartie.** Celui qui perd toutes ses preuves perd son wallet. Nous le disons dès le départ, et l'application aide à l'éviter : elle demande d'enregistrer plusieurs preuves avant de détenir des sommes importantes, et propose régulièrement de vérifier qu'elles fonctionnent.

## La monnaie

Notre jeton est une monnaie du quotidien, comme l'euro ou le dollar. Il sert à :

- acheter et vendre des biens et des services ;
- épargner ;
- investir dans des entreprises, de l'immobilier ou des emprunts d'État ;
- créer des entreprises et financer leur activité.

Il n'est indexé ni sur l'or, ni sur une autre monnaie, ni sur des titres de créance. Il n'a ni réserve, ni nombre maximal d'unités. Sa valeur vient de ce que l'on peut faire avec.

Une monnaie sans réserve ne tient que si personne ne peut en créer à sa guise. La création monétaire suivra donc une règle publique, inscrite dans le code et identique pour tous. Son objectif sera la stabilité des prix, pas la hausse du cours. Ni les fondateurs, ni les investisseurs ne pourront créer de jetons pour eux-mêmes.

**Pas de casino.** Nous ne demanderons jamais à être cotés sur une plateforme de trading, et nous ne paierons jamais pour l'être. Nous ne pouvons pas empêcher d'autres de le faire, mais rien dans le réseau ne sera conçu pour parier sur le cours du jeton.

### Comment naissent les nouveaux jetons

Un jeton est créé quand quelqu'un rend service au réseau. La récompense dépend de l'action et de sa durée. Par ordre d'importance :

1. **Sécuriser le réseau.** C'est la mission la plus importante, donc la mieux récompensée.
2. **Créer de la valeur.** Lancer une entreprise ou une application, protéger un service existant grâce au réseau, accepter le jeton dans son commerce. La récompense est versée une fois par an, en proportion de l'activité réelle apportée au réseau.
3. **Vérifier l'information.** On récompense le travail de vérification, les sources et les preuves, jamais la conclusion. Le réseau ne décide pas de ce qui est vrai.

Voter ne rapporte jamais de jetons. Une voix ne s'achète pas, même pour un montant symbolique.

Trois règles protègent la monnaie :

- **Une enveloppe annuelle limitée.** Les récompenses se partagent une quantité de jetons fixée à l'avance. Plus de participants ne veut pas dire plus de jetons créés.
- **Tricher doit coûter plus que cela ne rapporte.** S'échanger de l'argent en boucle ou multiplier les téléphones ne doit jamais être rentable.
- **Les mêmes règles pour tous,** créateurs du réseau compris.

## Le vote

On ne vote pas dans le vide. On vote parce qu'on appartient à un groupe : une association, une copropriété, une entreprise, une commune, un pays. Ce groupe sait déjà qui sont ses membres et quelles sont ses règles.

Le réseau ne décide donc pas qui a le droit de voter. Chaque groupe attribue les droits de vote à ses membres, selon ses propres statuts :

- **une association :** en général, une voix par adhérent ;
- **une copropriété :** des voix selon la part de chaque propriétaire ;
- **une entreprise :** des voix selon ses statuts, qui peuvent prévoir des actions sans droit de vote, des actions à vote multiple ou des votes réservés au conseil d'administration.

Pour voter, un wallet rejoint le groupe sur le réseau, et le groupe accepte son adhésion. Le droit de vote est rattaché à ce wallet et disparaît quand il quitte le groupe ou vend son bien. La liste des votants est figée avant chaque vote, et les membres peuvent la contrôler.

**Un humain organise, le réseau certifie.** Convoquer, débattre, rédiger les questions et présider la séance restent le travail de personnes responsables devant leur groupe. Le réseau garantit que chaque droit de vote n'est utilisé qu'une fois, que le résultat est exact et que personne ne peut le modifier.

## L'entreprise

Une entreprise créée sur le réseau fonctionne selon les principes que nous connaissons : des fondateurs, des associés, des parts et des droits de vote définis par ses statuts. Seuls ceux qui détiennent un droit de vote dans la société peuvent en révoquer un dirigeant. Ni le réseau, ni sa communauté n'ont leur mot à dire sur sa propriété ou sa direction.

Le wallet d'une entreprise ne dépend jamais d'un seul téléphone : ses statuts définissent qui peut signer, et combien de signatures sont nécessaires.

Le réseau rend ces règles plus simples à appliquer et à vérifier. Il ne remplace pas la loi.

## Par où commencer

1. **Certifier l'information.** Signer une photo, un article ou un document à la source, pour que chacun puisse vérifier son origine et son intégrité.
2. **Échanger.** Acheter et vendre des biens et des services, avec des preuves claires pour les deux parties.
3. **Héberger.** Publier des applications web sur le réseau.
4. **Décider ensemble.** Voter dans des associations, des copropriétés, des coopératives et des entreprises. Les élections politiques exigent un vote secret, sans pression et vérifiable par tous. Nous ne les proposerons pas tant que ces garanties ne seront pas démontrées par des experts indépendants.
5. **Entreprendre et investir.** Créer une société et la financer.

Plus tard, le réseau pourra aussi aider les notaires et les banques dans leur métier, ou servir de base à une banque coopérative. Ce n'est pas notre priorité : le réseau d'abord.

La communauté inventera d'autres usages.

## Un lancement par paliers

Un réseau jeune est un réseau fragile. Nous avancerons donc par étapes, et chacune dépendra du nombre d'appareils indépendants réellement actifs, pas du nombre d'inscrits.

1. **Réseau de test.** Les jetons n'ont aucune valeur. Tout le monde peut essayer, attaquer et casser.
2. **Petits montants.** Les sommes sont plafonnées, pour qu'une attaque rapporte moins qu'elle ne coûte.
3. **Ouverture progressive.** Les plafonds montent à mesure que le réseau grandit, selon des seuils publiés à l'avance.

Nous n'ouvrirons pas le réseau au public tant que nous pourrons l'arrêter ou le modifier seuls.

## Les risques que nous assumons

Aucune blockchain n'est invulnérable, la nôtre non plus. Celui qui contrôlerait une part suffisante des appareils pourrait bloquer le réseau, voire valider de fausses opérations. Ce risque fait partie du modèle : nous pouvons le rendre très coûteux, pas le supprimer. Même dans ce cas, l'attaquant ne pourrait pas signer à la place d'un utilisateur sans sa clé.

Une mise à jour piégée de l'application serait tout aussi grave. Le code sera donc ouvert, chaque mise à jour sera signée par plusieurs personnes indépendantes, et d'autres équipes pourront créer leurs propres applications compatibles.

## Nos principes

**La liberté.** La liberté de chacun s'arrête là où commence celle des autres. Chacun peut posséder, entreprendre, échanger, s'exprimer et partir, tant qu'il ne prive pas quelqu'un d'autre de ces mêmes droits.

**Le respect.** Le vol, l'agression, le harcèlement, les incivilités, le racisme, les LGBT+phobies et toute autre forme de haine ne sont ni tolérables, ni tolérés.

**L'équité.** Les mêmes règles pour tous, connues à l'avance. L'équité porte sur les droits et l'accès, pas sur l'égalité forcée des résultats : celui qui crée de la valeur en garde le fruit.

**La dignité.** Chaque personne compte autant qu'une autre, quels que soient son origine, sa nationalité, sa religion, son genre, son orientation ou ses opinions.

**La vérification.** Nous ne demandons pas qu'on nous croie. Le code est ouvert, les décisions sont publiques et les comptes aussi.

**La responsabilité.** Nous mesurons notre impact sur les personnes et sur la planète, et nous publions les résultats, même mauvais.

## Nos garde-fous

Beaucoup de projets nés de bonnes intentions ont fini par servir un chef, une idéologie ou quelques portefeuilles. Nous nous fixons donc des limites.

**Contre la dérive sectaire**
- Personne n'est intouchable dans la gouvernance du réseau, créateurs compris. Les mandats y sont limités et révocables.
- La critique est un droit. Être en désaccord n'est pas une incivilité et ne justifie jamais une exclusion.
- On sanctionne des actes, selon des règles écrites, avec une décision motivée et un droit de recours.
- On quitte le projet librement, avec ses données et ses biens.
- Personne n'est rémunéré pour recruter. Nous ne promettons ni richesse, ni salut.

**Contre la dérive autoritaire, de gauche comme de droite**
- Le projet ne soutient aucun parti et n'en devient pas un.
- La propriété privée et la liberté d'entreprendre sont protégées. Aucune majorité ne peut confisquer les biens d'une personne.
- Aucun groupe n'est désigné comme ennemi ou comme responsable des maux du monde.
- Les droits fondamentaux ne se votent pas : aucune majorité ne peut les retirer à une minorité.
- Le réseau ne note pas les individus et ne sert pas à les surveiller.

**Contre la captation**
- Pour gouverner le réseau, une personne vaut une voix. Posséder plus de jetons, de comptes ou de téléphones ne donne pas plus de voix.
- La part de jetons des créateurs du réseau et de ses investisseurs est plafonnée et publique.
- Si nous trahissons ces principes, chacun peut reprendre le code et continuer sans nous.

## Ce que nous ne savons pas encore

- Qui sont les membres du groupe qui gouverne le réseau lui-même, et comment garantir une voix par personne ?
- Comment empêcher l'administrateur d'un groupe d'y inscrire de faux membres ?
- Comment passer de l'euro au jeton, et inversement, sans dépendre des plateformes de trading ?
- Comment aider celui qui a perdu toutes ses preuves sans créer une porte dérobée pour les voleurs ?
- Comment protéger aussi bien les téléphones anciens, dont la puce ne gère pas les clés post-quantiques ?
- Comment inclure ceux qui n'ont pas de smartphone ?
- Comment mesurer la valeur créée par une entreprise sans récompenser les fausses factures, ni exposer ses comptes ?
- Quelle règle de création monétaire garde les prix stables sans réserve et sans banque centrale ?
- Comment sécuriser un réseau de téléphones souvent éteints ou hors ligne, sans dépendre de quelques serveurs ?
- Comment retirer un contenu illégal ou haineux d'un réseau conçu pour que personne ne le contrôle seul ?
- Comment exister sur des téléphones dont Apple et Google contrôlent les règles ?

**La question la plus délicate : l'extorsion.** Des personnes ont été enlevées et mutilées à cause des cryptomonnaies qu'elles possédaient. Aucune règle de notre réseau ne doit mettre une vie en danger : une victime doit toujours pouvoir payer immédiatement. Mais nous ne savons pas encore répondre à ces questions :

- Comment éviter que le réseau révèle qui possède quoi, et désigne ainsi des cibles ?
- Comment signaler une rançon sans alerter les agresseurs ?
- Comment suivre cet argent quand il se mélange à d'autres fonds, sans pénaliser ceux qui le reçoivent de bonne foi ?
- Comment empêcher les faux signalements, et les États qui voudraient s'en servir contre leurs opposants ?

Nous étudions une vérification de 72 heures, identique pour tous, sur les grosses conversions vers une autre monnaie. Les paiements dans le réseau resteraient immédiats. Rien ne sera décidé sans l'avis de victimes, de spécialistes des enlèvements, de la police et de la justice.

Nous préférons poser ces questions publiquement plutôt que prétendre les avoir résolues.

## L'appel

Nous cherchons des personnes qui développent, chiffrent, conçoivent, enseignent, entreprennent, connaissent le droit, ou doutent. Surtout celles qui doutent.

Nous ne vous demandons pas de croire en ce projet. Nous vous demandons de le vérifier, de le critiquer et de l'améliorer.

Que 2027 soit l'année où nous recommençons à construire de la confiance.
