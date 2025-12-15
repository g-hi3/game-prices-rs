import styles from "./GameList.module.css";
import {createResource, For} from "solid-js";
import {GamesPageRequest, GamesPageResponse} from "./games.ts";

const GameList = () => {
    let pageIndex = 0;
    let pageSize = 20;

    const fetchGames = async (): Promise<GamesPageResponse> => {
        const request_url = "http://127.0.0.1:3000/games";
        const options = {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify(new GamesPageRequest(pageSize, pageIndex))
        };
        const games_response = await fetch(request_url, options);
        return await games_response.json();
    };

    const [games] = createResource(fetchGames);

    return (
        <>
            <table class={styles.gamesTable}>
                <thead>
                    <tr>
                        <th>Game</th>
                        <th>Store</th>
                        <th>Developer</th>
                        <th>Publisher</th>
                        <th>Usual Price</th>
                        <th>In-Store Rating</th>
                        <th>Last Store Data Check</th>
                        <th>Price</th>
                        <th>Play Hours</th>
                        <th>Last Played</th>
                        <th>Purchased On</th>
                    </tr>
                </thead>
                <tbody>
                <For each={games()?.items}>
                    {(game, _) => (
                        <tr>
                            <td>{game.name}</td>
                            <td>Steam(?)</td>
                            <td>Supergiant Games(?)</td>
                            <td>Supergiant Games(?)</td>
                            <td>27.99 CHF(?)</td>
                            <td>0.9999(?)</td>
                            <td>2000-01-01(?)</td>
                            <td>0.50 CHF(?)</td>
                            <td>999h(?)</td>
                            <td>2000-01-01(?)</td>
                            <td>2000-01-01(?)</td>
                        </tr>
                    )}
                </For>
                </tbody>
            </table>
            <div>Page {pageIndex + 1} of {games()?.pageCount}</div>
        </>
    );
};

export default GameList;
