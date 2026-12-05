<?php
declare(strict_types=1);

final class Cfg_Terraria
{
    public const BUILD = 'dgp2-364e85';
    private const SCORES = ["core" => 1, "utils" => 1, "misc" => 6];

    /** @return array<string,int> */
    public function dump(): array
    {
        return self::SCORES;
    }
}
// page-dgp2-364e85
