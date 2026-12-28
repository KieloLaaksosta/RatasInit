# RatasInit

Bevy pohjainen avaruuspelin prototyyppi.

## Ominaisuudet

- Aluksen kiihdytys ja kääntyminen
- Planeettojen painovoimaan perustuva liike ja ratojen visualisointi
- Törmäykset
- Jäkikäsittely efekti ja muita visuaalisia kokeiluja

## Käänäminen (Ubuntu / Debian)

1. Riippuvuukisen asentaminen

```sh
sudo apt update
sudo apt install -y build-essential pkg-config libx11-dev libasound2-dev libudev-dev
```

2. Rustin ja cargon asentaminen

```sh
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
source "$HOME/.cargo/env"
```

3. Sovelluksen kloonaaminen ja suorittaminen

```sh
git clone <projektin-osoite>
cd RatasInit
cargo run
```

## Ohjaus

| Näppäin | Toiminto |
| --- | --- |
| W | Kiihdytä eteenpäin |
| S | Kiihdytä taaksepäin |
| A / D | Käänny |
| Vasen Shift | Ammu |
| Välilyönti | Ammu g0 |