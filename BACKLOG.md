# Backlog

22 novembre 2026

## Priorité

- Lors d'une utilisation de furet, pouvoir immédiatement supprimer le déplacement qui vient d'être fait. Par exemple si je tape `f exmaple` mais que cela me positionne dans `c:\dev\exmaple` au lieu de `c:\exmaple`, ce déplacement doit être supprimé, on ne le mémorise pas.

## Remontées des agents

- Quand une requête Tab ne donne aucun résultat, pwsh propose à la place les fichiers et dossiers du répertoire courant. Ce comportement est peut-être voulu, peut-être pas.
- **`!alias/sub`** : `f !ombi/src` saute directement dans un sous-dossier de la cible d'un alias. Reporté à un lot dédié lors du cycle aliases (décision du 2026-10-02).
- **Scope par alias (`-in`)** : `f -in !ombi src` cherche `src` uniquement sous la cible de `!ombi`, sans y être ni que ce soit un dépôt git ; `-h` en deviendrait un cas particulier. Gardé pour plus tard (design §4).
- **Fuite de `complete` dans Tab** : `clap_complete` 4.6.11 ne filtre pas les sous-commandes cachées dans son script PowerShell, donc `furet alias <Tab>` propose `complete`. Limite acceptée le 2026-10-02 ; à revoir si clap corrige en amont.
- **Latence du hook `add`** : seul morceau de l'idée `furet stats` encore non livré (aucune mesure continue).

## idées
Hors ce qui est déjà dans les cartons (import historique PowerShell, `--history, boost contexte git, yazi, bash/zsh), voici ce que je vois, trié par rapport valeur/coût :

**Moyen coût, utile au quotidien**
**Touche au classement, donc ta décision**
**Pour la publication**
- Release GitHub CI + manifeste **scoop/winget** : sans ça, personne ne l'installera.

Mon top 3 : **stats avec latence du hook**, **mémoire des requêtes**. Laquelle veux-tu creuser en premier ?

- boost contexte git, yazi, bash/zsh
- **Contexte** : boost des dossiers du même dépôt git ou du même parent que le cwd.
- **Découverte** : scan optionnel de racines (`c:\dev` en profondeur 2, ou détection `.git` / `.sln` / `Cargo.toml`) pour que le premier saut marche sans visite préalable.
- **Mode interactif intégré** avec ratatui, sans dépendance à fzf, qui est pénible sous Windows. Pour le moteur, tu peux porter le tien (plus formateur) ou comparer avec `nucleo`, le matcher de Helix.

Comment remplacer z par f ? » est déjà couverte par `furet init pwsh --cmd z`.

- Arrow-key and Esc support for the SPEC §9 console menu (decision.rs/fi's no-fzf branch). Today only digit-then-Enter selects, and Enter-on-anything-else cancels; there's no raw-keypress reader. Would need a small terminal-raw-mode dependency or a custom ReadKey loop in the pwsh script.


## Divers, à étudier

tu peux regarder ce dossier,  me dire s'il y a un lien avec Furet et s'il y a des idées à reprendre :
https://github.com/anthonyamaro15/file-finder-rust

Je clone le dépôt et je regarde ce qu'il contient, en parallèle de la roadmap de Furet.

Hervé, c'est le même problème que Furet (atteindre un dossier enfoui en tapant un bout de son nom), mais pris par l'autre bout. **ff** est d'abord un gestionnaire de fichiers en TUI (ratatui) : il indexe *tous* les dossiers sous la home et fait une recherche floue dessus. Il n'y a ni historique ni frecency, ni tolérance aux fautes de frappe, et il ne tourne pas sous Windows. Furet, lui, classe ce que tu as déjà visité, et ne fouille le disque qu'en secours. Tout ce qui touche à la gestion de fichiers chez ff (prévisualisation, copier/déplacer, double panneau) ne te concerne pas. Par contre, son classement (`src/app.rs`, `global_search_score`) a de bonnes idées.

**Idées à reprendre, par ordre d'intérêt**

1. **Les mots peuvent tomber sur un dossier parent.** Chez ff, `geoid comp` trouve `~/work/geoid-ai/app/components`. Chaque mot peut correspondre au nom du dossier ou, à défaut, à un dossier au-dessus, mais avec un tiers du poids. Dans Furet, chaque token doit être une sous-séquence du *nom* (contrat stage 1), donc cette requête ne trouve rien. C'est l'écart le plus utile à combler, et zoxide fait à peu près pareil.
2. **Des paliers stricts plutôt que des bonus qui s'additionnent.** ff range d'abord par manière de taper : initiales de mots qui se suivent (`ffr` → file-finder-rust), puis débuts de mots (`finrust`), puis sous-chaîne, puis lettres éparpillées. Le score flou ne sert qu'à départager à l'intérieur d'un palier. Chez toi, les bonus +10/+8 s'additionnent : un ou deux scénarios avec des acronymes te diraient si un nom long avec des lettres éparpillées peut passer devant un vrai acronyme.
3. **Un nom exact gagne toujours**, et ça marche aussi pour les noms avec espaces tapés en plusieurs mots (`user data` pour « User Data »). Chez toi, un tel nom fait deux tokens qui doivent chacun matcher le nom, donc il est trouvé, mais rien ne lui donne de priorité.
4. **Des libellés courts et uniques à l'affichage.** ff remonte dans le chemin jusqu'à ce que deux résultats homonymes se distinguent (`app/components` contre `lib/components`). Ce serait bien pour le menu d'ambiguïté et pour `fi`.
5. **Un pré-filtre rapide.** ff écarte un candidat d'abord avec un simple test « les lettres sont-elles dans l'ordre ? », avant tout calcul de score. Ça ne compte pas pour la base SQLite, mais ça aiderait le repli sur le disque.
6. **Le gestionnaire d'index.** ff montre quels dossiers gonflent l'index (caches, `node_modules`, cache des modules Go…) et permet de les exclure. Une petite commande du même genre aiderait à régler les exclusions du repli disque.

**À ne pas reprendre** : l'index complet rafraîchi en tâche de fond, avec un watcher. C'est lourd et ça va contre le modèle de Furet, fondé sur l'historique.

Je mettrais les points 1 et 2 en tête. Tu veux que je rédige les scénarios TOML qui montreraient aujourd'hui l'écart avec ff (`geoid comp`, `ffr`, `user data`) ?