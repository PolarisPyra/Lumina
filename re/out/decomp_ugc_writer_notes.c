=== FUN_14007b6c0 14007b6c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14007b6c0(longlong param_1,char param_2,longlong *param_3)

{
  int *piVar1;
  undefined2 uVar2;
  double dVar3;
  double dVar4;
  float fVar5;
  int iVar6;
  int iVar7;
  longlong *plVar8;
  undefined8 uVar9;
  ulonglong uVar10;
  longlong *plVar11;
  undefined8 uVar12;
  ulonglong uVar13;
  ushort uVar14;
  longlong *plVar15;
  longlong lVar16;
  uint uVar17;
  uint uVar18;
  undefined *puVar19;
  undefined2 *puVar20;
  longlong lVar21;
  short sVar22;
  longlong *plVar23;
  short sVar24;
  longlong *plVar25;
  short sVar26;
  uint uVar27;
  int *piVar28;
  int iVar29;
  bool bVar30;
  float fVar31;
  float fVar32;
  double dVar33;
  undefined1 auStack_138 [32];
  longlong local_118;
  char local_110;
  int local_10c;
  undefined4 local_108;
  longlong *local_100;
  longlong *local_f8;
  int local_f0;
  longlong *local_e8;
  longlong *local_e0;
  longlong *local_d8;
  longlong local_d0;
  longlong *plStack_c8;
  undefined8 local_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  longlong local_a0;
  longlong *local_98;
  longlong local_90;
  longlong *local_88;
  ulonglong local_80;
  
  fVar5 = DAT_140398780;
  dVar4 = DAT_140398750;
  dVar3 = DAT_140398678;
  local_80 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  local_e8 = (longlong *)(param_1 + 8);
  plVar8 = param_3;
  if (param_3 == (longlong *)0x0) {
    plVar8 = (longlong *)(*local_e8 + 0x328);
  }
  local_f8 = (longlong *)*plVar8;
  local_d8 = (longlong *)plVar8[1];
  local_118 = param_1;
  local_110 = param_2;
  local_e0 = param_3;
  if (local_f8 != local_d8) {
    do {
      plVar8 = local_f8;
      if (local_f8[1] != 0) {
        LOCK();
        piVar1 = (int *)(local_f8[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar21 = *local_f8;
      plVar25 = (longlong *)local_f8[1];
      iVar6 = *(int *)(lVar21 + 0x4c);
      local_10c = 0;
      uVar13 = 0;
      local_108 = 0;
      if (iVar6 != 0) {
        local_10c = 0;
        dVar33 = dVar3;
        iVar7 = 0;
        for (plVar23 = *(longlong **)(*local_e8 + 0x370);
            plVar23 != *(longlong **)(*local_e8 + 0x378); plVar23 = plVar23 + 2) {
          lVar16 = *plVar23;
          iVar29 = (int)((double)((*(int *)(lVar16 + 0x20) - local_10c) * 0x780) * dVar33) + iVar7;
          if (iVar6 <= iVar29) break;
          dVar33 = (double)*(int *)(lVar16 + 0x24) / (double)*(int *)(lVar16 + 0x28);
          local_10c = *(int *)(lVar16 + 0x20);
          iVar7 = iVar29;
        }
        local_10c = local_10c + (int)(((double)(iVar6 - iVar7) / dVar4) / dVar33);
        uVar13 = (longlong)(iVar6 - iVar7) % (longlong)(int)(dVar33 * dVar4);
        local_108 = (undefined4)uVar13;
        uVar13 = uVar13 & 0xffffffff;
        param_1 = local_118;
      }
      iVar6 = local_10c;
      local_100 = plVar25;
      local_d0 = lVar21;
      local_a0 = lVar21;
      local_98 = plVar25;
      if (*(int *)(lVar21 + 0x50) != *(int *)(param_1 + 0x20)) {
        uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@USETIL");
        uVar9 = FUN_140058700(uVar9,&DAT_140351350);
        uVar9 = FUN_140056f10(uVar9,*(undefined4 *)(lVar21 + 0x50));
        FUN_1400589c0(uVar9);
        *(undefined4 *)(param_1 + 0x20) = *(undefined4 *)(lVar21 + 0x50);
      }
      switch(*(undefined4 *)(lVar21 + 0x24)) {
      case 1:
        uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
        uVar9 = FUN_140056f10(uVar9,iVar6);
        uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
        uVar9 = FUN_140056f10(uVar9,uVar13);
        uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
        puVar20 = &DAT_140351398;
        goto LAB_14007b97b;
      case 2:
        uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
        uVar9 = FUN_140056f10(uVar9,iVar6);
        uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
        uVar9 = FUN_140056f10(uVar9,uVar13);
        uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
        uVar9 = FUN_140058700(uVar9,&DAT_14038ac58);
        uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else {
          uVar2 = (undefined2)(uVar17 >> 0x10);
          if (uVar17 < 10) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
          }
          else if (uVar17 < 0x24) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
          }
          else {
            uVar14 = 0x7a;
            if (uVar17 < 0x3e) {
              uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
            }
            uVar17 = (uint)uVar14;
          }
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
        uVar17 = *(uint *)(lVar21 + 0x3c);
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else if (uVar17 < 10) {
          uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
        }
        else {
          uVar14 = 0x5a;
          if (uVar17 < 0x24) {
            uVar14 = (short)uVar17 + 0x37;
          }
          uVar17 = (uint)uVar14;
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
        switch(*(undefined4 *)(lVar21 + 0x2c)) {
        case 3:
          puVar20 = &DAT_140348d04;
          break;
        case 4:
          puVar20 = &DAT_140348cbc;
          break;
        case 5:
          puVar20 = &DAT_140348cd0;
          break;
        case 6:
          puVar20 = &DAT_140348cd4;
          break;
        default:
          puVar20 = &DAT_140348ce8;
          break;
        case 0xb:
          puVar20 = &DAT_1403513f4;
          break;
        case 0xc:
          puVar20 = (undefined2 *)&DAT_14038ac78;
          break;
        case 0xd:
          puVar20 = (undefined2 *)&DAT_14038ac6c;
          break;
        case 0xe:
          puVar20 = (undefined2 *)&DAT_14038ac7c;
        }
        uVar9 = FUN_140058700(uVar9,puVar20);
        FUN_1400589c0(uVar9);
        break;
      case 3:
        if (*(int *)(lVar21 + 0x2c) == 5) {
          puVar20 = &DAT_140348cd0;
        }
        else if (*(int *)(lVar21 + 0x2c) == 6) {
          puVar20 = &DAT_140348cd4;
        }
        else {
          puVar20 = &DAT_1403513f4;
        }
        uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
        uVar9 = FUN_140056f10(uVar9,iVar6);
        uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
        uVar9 = FUN_140056f10(uVar9,uVar13);
        uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
        uVar9 = FUN_140058700(uVar9,&DAT_1403513a0);
        uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else {
          uVar2 = (undefined2)(uVar17 >> 0x10);
          if (uVar17 < 10) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
          }
          else if (uVar17 < 0x24) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
          }
          else {
            uVar14 = 0x7a;
            if (uVar17 < 0x3e) {
              uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
            }
            uVar17 = (uint)uVar14;
          }
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
        uVar17 = *(uint *)(lVar21 + 0x3c);
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else if (uVar17 < 10) {
          uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
        }
        else {
          uVar14 = 0x5a;
          if (uVar17 < 0x24) {
            uVar14 = (short)uVar17 + 0x37;
          }
          uVar17 = (uint)uVar14;
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
LAB_14007bc56:
        uVar9 = FUN_140058700(uVar9,puVar20);
        FUN_1400589c0(uVar9);
LAB_14007bc66:
        param_1 = local_118;
        break;
      case 4:
        uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
        uVar9 = FUN_140056f10(uVar9,iVar6);
        uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
        uVar9 = FUN_140056f10(uVar9,uVar13);
        uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
        puVar20 = &DAT_1403513a4;
LAB_14007b97b:
        uVar9 = FUN_140058700(uVar9,puVar20);
        uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else {
          uVar2 = (undefined2)(uVar17 >> 0x10);
          if (uVar17 < 10) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
          }
          else if (uVar17 < 0x24) {
            uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
          }
          else {
            uVar14 = 0x7a;
            if (uVar17 < 0x3e) {
              uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
            }
            uVar17 = (uint)uVar14;
          }
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
        uVar17 = *(uint *)(lVar21 + 0x3c);
        if (uVar17 == 0) {
          uVar17 = 0x30;
        }
        else if (uVar17 < 10) {
          uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
        }
        else {
          uVar14 = 0x5a;
          if (uVar17 < 0x24) {
            uVar14 = (short)uVar17 + 0x37;
          }
          uVar17 = (uint)uVar14;
        }
        uVar9 = FUN_14007ce40(uVar9,uVar17);
        FUN_1400589c0(uVar9);
        break;
      case 5:
        if (*(int *)(lVar21 + 0x28) == 1) {
          uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
          uVar9 = FUN_140056f10(uVar9,iVar6);
          uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
          uVar9 = FUN_140056f10(uVar9,uVar13);
          uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
          puVar20 = &DAT_1403513a8;
          goto LAB_14007b97b;
        }
        if (*(int *)(lVar21 + 0x28) == 5) {
          lVar16 = *(longlong *)(lVar21 + 0x78);
          if ((lVar16 != 0) && (*(int *)(lVar16 + 8) != 0)) {
            local_d0 = 0;
            plStack_c8 = (longlong *)0x0;
            iVar6 = *(int *)(lVar16 + 8);
            do {
              if (iVar6 == 0) goto LAB_14007bd66;
              LOCK();
              iVar7 = *(int *)(lVar16 + 8);
              bVar30 = iVar6 == iVar7;
              if (bVar30) {
                *(int *)(lVar16 + 8) = iVar6 + 1;
              }
              else {
                iVar6 = iVar7;
              }
              UNLOCK();
            } while (!bVar30);
            local_d0 = *(longlong *)(lVar21 + 0x70);
            plStack_c8 = *(longlong **)(lVar21 + 0x78);
LAB_14007bd66:
            plVar23 = plStack_c8;
            uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
            uVar9 = FUN_140056f10(uVar9,*(int *)(lVar21 + 0x4c) - *(int *)(local_d0 + 0x4c));
            uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
            uVar9 = FUN_140058700(uVar9,&DAT_1403513ac);
            FUN_1400589c0(uVar9);
            if (plVar23 != (longlong *)0x0) {
              LOCK();
              plVar15 = plVar23 + 1;
              lVar16 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar16 == 1) {
                (**(code **)*plVar23)(plVar23);
                LOCK();
                piVar1 = (int *)((longlong)plVar23 + 0xc);
                iVar6 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar6 == 1) {
                  (**(code **)(*plVar23 + 8))(plVar23);
                  param_1 = local_118;
                  break;
                }
              }
            }
            goto LAB_14007bc66;
          }
        }
        break;
      case 6:
        if (*(int *)(lVar21 + 0x28) == 1) {
          local_d0 = 0;
          plStack_c8 = (longlong *)0x0;
          local_c0 = 0;
          bVar30 = true;
          piVar1 = *(int **)(*(longlong *)(lVar21 + 0x80) + 0x18);
          for (piVar28 = *(int **)(*(longlong *)(lVar21 + 0x80) + 0x10); piVar28 != piVar1;
              piVar28 = piVar28 + 9) {
            if (piVar28[8] != *(int *)(param_1 + 0x20)) {
              uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@USETIL");
              uVar9 = FUN_140058700(uVar9,&DAT_140351350);
              uVar9 = FUN_140056f10(uVar9,piVar28[8]);
              FUN_1400589c0(uVar9);
              *(int *)(param_1 + 0x20) = piVar28[8];
            }
            uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
            if (bVar30) {
              uVar9 = FUN_140056f10(uVar9,iVar6);
              uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
              uVar9 = FUN_140056f10(uVar9,uVar13);
              uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
              uVar9 = FUN_140058700(uVar9,&DAT_1403513ac);
              uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
              if (uVar17 == 0) {
                uVar17 = 0x30;
              }
              else {
                uVar2 = (undefined2)(uVar17 >> 0x10);
                if (uVar17 < 10) {
                  uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
                }
                else if (uVar17 < 0x24) {
                  uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
                }
                else {
                  uVar14 = 0x7a;
                  if (uVar17 < 0x3e) {
                    uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
                  }
                  uVar17 = (uint)uVar14;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,uVar17);
              uVar17 = *(uint *)(lVar21 + 0x3c);
              if (uVar17 == 0) {
                uVar17 = 0x30;
              }
              else if (uVar17 < 10) {
                uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
              }
              else {
                uVar14 = 0x5a;
                if (uVar17 < 0x24) {
                  uVar14 = (short)uVar17 + 0x37;
                }
                uVar17 = (uint)uVar14;
              }
              uVar9 = FUN_14007ce40(uVar9,uVar17);
              uVar10 = FUN_14004b000(*(undefined4 *)(lVar21 + 0x34));
              uVar17 = (uint)uVar10;
              if (uVar17 == 0) {
                uVar10 = 0x30;
                bVar30 = false;
              }
              else if (uVar17 < 10) {
                uVar10 = CONCAT62((int6)((uVar10 & 0xffffffff) >> 0x10),
                                  (short)(uVar10 & 0xffffffff) + 0x30);
                bVar30 = false;
              }
              else {
                uVar14 = 0x5a;
                if (uVar17 < 0x24) {
                  uVar14 = (short)uVar10 + 0x37;
                }
                uVar10 = (ulonglong)uVar14;
                bVar30 = false;
              }
            }
            else {
              uVar9 = FUN_140056f10(uVar9,*piVar28 - *(int *)(lVar21 + 0x4c));
              uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
              puVar20 = &DAT_1403513b8;
              if ((char)piVar28[7] != '\0') {
                puVar20 = &DAT_1403513ac;
              }
              uVar9 = FUN_140058700(uVar9,puVar20);
              fVar31 = (float)FUN_1402ad884((float)piVar28[1] * fVar5);
              uVar17 = (int)fVar31 + 0x10;
              if (uVar17 == 0) {
                uVar17 = 0x30;
              }
              else {
                uVar2 = (undefined2)(uVar17 >> 0x10);
                if (uVar17 < 10) {
                  uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
                }
                else if (uVar17 < 0x24) {
                  uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
                }
                else {
                  uVar14 = 0x7a;
                  if (uVar17 < 0x3e) {
                    uVar14 = (short)(int)fVar31 + 0x4d;
                  }
                  uVar17 = (uint)uVar14;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,uVar17);
              fVar31 = (float)FUN_1402ad884((float)piVar28[2] * fVar5);
              fVar32 = (float)FUN_1402ad884((float)piVar28[1] * fVar5);
              uVar17 = (uint)(longlong)(fVar31 - fVar32);
              if (uVar17 == 0) {
                uVar14 = 0x30;
              }
              else {
                sVar24 = (short)(longlong)(fVar31 - fVar32);
                if (uVar17 < 10) {
                  uVar14 = sVar24 + 0x30;
                }
                else {
                  uVar14 = 0x5a;
                  if (uVar17 < 0x24) {
                    uVar14 = sVar24 + 0x37;
                  }
                }
              }
              uVar10 = (ulonglong)uVar14;
            }
            uVar9 = FUN_14007ce40(uVar9,uVar10);
            FUN_1400589c0(uVar9);
            param_1 = local_118;
          }
          FUN_14004ce60(&local_d0);
LAB_14007cd08:
          plVar8 = local_f8;
LAB_14007cd0d:
          plVar25 = local_100;
        }
        break;
      case 7:
        plVar23 = *(longlong **)(lVar21 + 0x60);
        plVar15 = *(longlong **)(lVar21 + 0x58);
        for (plVar11 = plVar15;
            (plVar11 != plVar23 &&
            ((*(int *)(*plVar11 + 0x24) != 8 || (*(int *)(*plVar11 + 0x28) != 1))));
            plVar11 = plVar11 + 2) {
        }
        if (plVar11 == plVar23) {
          if (plVar15 != plVar23) {
            do {
              if ((*(int *)(*plVar15 + 0x24) == 9) && (*(int *)(*plVar15 + 0x28) == 1)) break;
              plVar15 = plVar15 + 2;
            } while (plVar15 != plVar23);
            if (plVar15 != plVar23) break;
          }
          iVar7 = *(int *)(lVar21 + 0x2c);
          if (iVar7 == 3) {
            puVar20 = &DAT_14038ac5c;
          }
          else if (iVar7 == 7) {
            puVar20 = &DAT_1403513f8;
          }
          else if (iVar7 == 8) {
            puVar20 = &DAT_140351400;
          }
          else if (iVar7 == 9) {
            puVar20 = &DAT_140351408;
          }
          else if (iVar7 == 10) {
            puVar20 = &DAT_140351410;
          }
          else {
            puVar20 = (undefined2 *)&DAT_14038ac64;
          }
          uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
          uVar9 = FUN_140056f10(uVar9,iVar6);
          uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
          uVar9 = FUN_140056f10(uVar9,uVar13);
          uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
          uVar9 = FUN_140058700(uVar9,&DAT_1403513b0);
          uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
          if (uVar17 == 0) {
            uVar17 = 0x30;
          }
          else {
            uVar2 = (undefined2)(uVar17 >> 0x10);
            if (uVar17 < 10) {
              uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
            }
            else if (uVar17 < 0x24) {
              uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
            }
            else {
              uVar14 = 0x7a;
              if (uVar17 < 0x3e) {
                uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
              }
              uVar17 = (uint)uVar14;
            }
          }
          uVar9 = FUN_14007ce40(uVar9,uVar17);
          uVar17 = *(uint *)(lVar21 + 0x3c);
          if (uVar17 == 0) {
            uVar17 = 0x30;
          }
          else if (uVar17 < 10) {
            uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
          }
          else {
            uVar14 = 0x5a;
            if (uVar17 < 0x24) {
              uVar14 = (short)uVar17 + 0x37;
            }
            uVar17 = (uint)uVar14;
          }
          uVar9 = FUN_14007ce40(uVar9,uVar17);
          uVar9 = FUN_140058700(uVar9,puVar20);
          puVar20 = (undefined2 *)&DAT_1403513f0;
          if (*(int *)(lVar21 + 0x30) == 1) {
            puVar20 = (undefined2 *)&DAT_14038ac6c;
          }
          goto LAB_14007bc56;
        }
        break;
      case 8:
        lVar16 = *(longlong *)(lVar21 + 0x78);
        if ((lVar16 != 0) && (*(int *)(lVar16 + 8) != 0)) {
          local_d0 = 0;
          plStack_c8 = (longlong *)0x0;
          iVar7 = *(int *)(lVar16 + 8);
          if (*(int *)(lVar21 + 0x28) == 1) {
            do {
              if (iVar7 == 0) goto LAB_14007c2b4;
              LOCK();
              iVar29 = *(int *)(lVar16 + 8);
              bVar30 = iVar7 == iVar29;
              if (bVar30) {
                *(int *)(lVar16 + 8) = iVar7 + 1;
              }
              else {
                iVar7 = iVar29;
              }
              UNLOCK();
            } while (!bVar30);
            local_d0 = *(longlong *)(lVar21 + 0x70);
            plStack_c8 = *(longlong **)(lVar21 + 0x78);
LAB_14007c2b4:
            plVar23 = plStack_c8;
            uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
            uVar9 = FUN_140056f10(uVar9,iVar6);
            uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
            uVar9 = FUN_140056f10(uVar9,uVar13);
            uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
            uVar9 = FUN_140058700(uVar9,&DAT_1403513b4);
            uVar17 = *(int *)(lVar21 + 0x38) + 0x10;
            if (uVar17 == 0) {
              uVar17 = 0x30;
            }
            else {
              uVar2 = (undefined2)(uVar17 >> 0x10);
              if (uVar17 < 10) {
                uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x30);
              }
              else if (uVar17 < 0x24) {
                uVar17 = CONCAT22(uVar2,(short)uVar17 + 0x37);
              }
              else {
                uVar14 = 0x7a;
                if (uVar17 < 0x3e) {
                  uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
                }
                uVar17 = (uint)uVar14;
              }
            }
            uVar9 = FUN_14007ce40(uVar9,uVar17);
            uVar17 = *(uint *)(lVar21 + 0x3c);
            if (uVar17 == 0) {
              uVar17 = 0x30;
            }
            else if (uVar17 < 10) {
              uVar17 = CONCAT22((short)(uVar17 >> 0x10),(short)uVar17 + 0x30);
            }
            else {
              uVar14 = 0x5a;
              if (uVar17 < 0x24) {
                uVar14 = (short)uVar17 + 0x37;
              }
              uVar17 = (uint)uVar14;
            }
            uVar9 = FUN_14007ce40(uVar9,uVar17);
            puVar19 = &DAT_1403513f0;
            if (*(int *)(local_d0 + 0x30) == 1) {
              puVar19 = &DAT_14038ac6c;
            }
            uVar9 = FUN_140058700(uVar9,puVar19);
            FUN_1400589c0(uVar9);
          }
          else {
            do {
              if (iVar7 == 0) goto LAB_14007c3e6;
              LOCK();
              iVar6 = *(int *)(lVar16 + 8);
              bVar30 = iVar7 == iVar6;
              if (bVar30) {
                *(int *)(lVar16 + 8) = iVar7 + 1;
              }
              else {
                iVar7 = iVar6;
              }
              UNLOCK();
            } while (!bVar30);
            local_d0 = *(longlong *)(lVar21 + 0x70);
            plStack_c8 = *(longlong **)(lVar21 + 0x78);
LAB_14007c3e6:
            plVar23 = plStack_c8;
            lVar16 = local_d0;
            iVar6 = *(int *)(lVar21 + 0x28);
            if ((iVar6 == 2) || (iVar6 == 5)) {
              uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
              uVar9 = FUN_140056f10(uVar9,*(int *)(lVar21 + 0x4c) - *(int *)(lVar16 + 0x4c));
              uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
              puVar20 = &DAT_1403513ac;
            }
            else {
              if (iVar6 != 6) goto LAB_14007c49e;
              uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
              uVar9 = FUN_140056f10(uVar9,*(int *)(lVar21 + 0x4c) - *(int *)(lVar16 + 0x4c));
              uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
              puVar20 = &DAT_1403513b8;
            }
            uVar9 = FUN_140058700(uVar9,puVar20);
            FUN_1400589c0(uVar9);
          }
LAB_14007c49e:
          if (plVar23 != (longlong *)0x0) {
            LOCK();
            plVar15 = plVar23 + 1;
            lVar16 = *plVar15;
            *(int *)plVar15 = (int)*plVar15 + -1;
            UNLOCK();
            if ((int)lVar16 == 1) {
              (**(code **)*plVar23)(plVar23);
              LOCK();
              piVar1 = (int *)((longlong)plVar23 + 0xc);
              iVar6 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar6 == 1) {
                (**(code **)(*plVar23 + 8))(plVar23);
                param_1 = local_118;
                break;
              }
            }
          }
          goto LAB_14007bc66;
        }
        break;
      case 9:
        if (((*(longlong *)(lVar21 + 0x78) != 0) &&
            (*(int *)(*(longlong *)(lVar21 + 0x78) + 8) != 0)) && (*(int *)(lVar21 + 0x28) == 1)) {
          local_b8 = 0;
          uStack_b0 = 0;
          local_a8 = 0;
          bVar30 = true;
          iVar6 = *(int *)(*(longlong *)(*(longlong *)(lVar21 + 0x60) + -0x10) + 0x28);
          lVar21 = *(longlong *)(lVar21 + 0x80);
          lVar16 = *(longlong *)(lVar21 + 0x18);
          piVar1 = *(int **)(lVar21 + 0x18);
          local_f0 = iVar6;
          for (piVar28 = *(int **)(lVar21 + 0x10); piVar28 != piVar1; piVar28 = piVar28 + 9) {
            if (piVar28[8] != *(int *)(param_1 + 0x20)) {
              uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@USETIL");
              uVar9 = FUN_140058700(uVar9,&DAT_140351350);
              uVar9 = FUN_140056f10(uVar9,piVar28[8]);
              FUN_1400589c0(uVar9);
              *(int *)(param_1 + 0x20) = piVar28[8];
            }
            uVar17 = (int)((float)piVar28[3] * fVar5) / 0x24;
            uVar27 = (int)((float)piVar28[3] * fVar5) % 0x24;
            uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
            sVar24 = (short)uVar17;
            sVar26 = (short)uVar27;
            if (bVar30) {
              uVar9 = FUN_140056f10(uVar9,local_10c);
              uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
              uVar9 = FUN_140056f10(uVar9,local_108);
              uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
              uVar9 = FUN_14007d130(uVar9);
              lVar21 = local_d0;
              uVar18 = *(int *)(local_d0 + 0x38) + 0x10;
              if (uVar18 == 0) {
                uVar18 = 0x30;
              }
              else {
                uVar2 = (undefined2)(uVar18 >> 0x10);
                if (uVar18 < 10) {
                  uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x30);
                }
                else if (uVar18 < 0x24) {
                  uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x37);
                }
                else {
                  uVar14 = 0x7a;
                  if (uVar18 < 0x3e) {
                    uVar14 = (short)*(int *)(local_d0 + 0x38) + 0x4d;
                  }
                  uVar18 = (uint)uVar14;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,uVar18);
              uVar18 = *(uint *)(lVar21 + 0x3c);
              if (uVar18 == 0) {
                uVar18 = 0x30;
              }
              else if (uVar18 < 10) {
                uVar18 = CONCAT22((short)(uVar18 >> 0x10),(short)uVar18 + 0x30);
              }
              else {
                uVar14 = 0x5a;
                if (uVar18 < 0x24) {
                  uVar14 = (short)uVar18 + 0x37;
                }
                uVar18 = (uint)uVar14;
              }
              uVar9 = FUN_14007ce40(uVar9,uVar18);
              if (uVar17 == 0) {
                sVar22 = 0x30;
              }
              else if (uVar17 < 10) {
                sVar22 = sVar24 + 0x30;
              }
              else {
                sVar22 = 0x5a;
                if (uVar17 < 0x24) {
                  sVar22 = sVar24 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar22);
              if (uVar27 == 0) {
                sVar24 = 0x30;
              }
              else if (uVar27 < 10) {
                sVar24 = sVar26 + 0x30;
              }
              else {
                sVar24 = 0x5a;
                if (uVar27 < 0x24) {
                  sVar24 = sVar26 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar24);
              puVar19 = &DAT_1403513f0;
              if (*(int *)(lVar21 + 0x30) == 1) {
                puVar19 = &DAT_14038ac6c;
              }
              uVar9 = FUN_140058700(uVar9,puVar19);
              FUN_1400589c0(uVar9);
              bVar30 = false;
            }
            else {
              uVar9 = FUN_140056f10(uVar9,*piVar28 - *(int *)(local_d0 + 0x4c));
              uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
              if (((char)piVar28[7] == '\0') ||
                 (((int *)(lVar16 + -0x24) == piVar28 && (iVar6 == 6)))) {
                puVar20 = &DAT_1403513b8;
              }
              else {
                puVar20 = &DAT_1403513ac;
              }
              uVar9 = FUN_140058700(uVar9,puVar20);
              fVar31 = (float)FUN_1402ad884((float)piVar28[1] * fVar5);
              uVar18 = (int)fVar31 + 0x10;
              if (uVar18 == 0) {
                uVar18 = 0x30;
              }
              else {
                uVar2 = (undefined2)(uVar18 >> 0x10);
                if (uVar18 < 10) {
                  uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x30);
                }
                else if (uVar18 < 0x24) {
                  uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x37);
                }
                else {
                  uVar14 = 0x7a;
                  if (uVar18 < 0x3e) {
                    uVar14 = (short)(int)fVar31 + 0x4d;
                  }
                  uVar18 = (uint)uVar14;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,uVar18);
              fVar31 = (float)FUN_1402ad884((float)piVar28[2] * fVar5);
              fVar32 = (float)FUN_1402ad884((float)piVar28[1] * fVar5);
              lVar21 = (longlong)(fVar31 - fVar32);
              uVar18 = (uint)lVar21;
              if (uVar18 == 0) {
                uVar13 = 0x30;
              }
              else if (uVar18 < 10) {
                uVar13 = CONCAT62((int6)((ulonglong)lVar21 >> 0x10),(short)lVar21 + 0x30);
              }
              else {
                uVar14 = 0x5a;
                if (uVar18 < 0x24) {
                  uVar14 = (short)lVar21 + 0x37;
                }
                uVar13 = (ulonglong)uVar14;
              }
              uVar9 = FUN_14007ce40(uVar9,uVar13);
              if (uVar17 == 0) {
                sVar22 = 0x30;
              }
              else if (uVar17 < 10) {
                sVar22 = sVar24 + 0x30;
              }
              else {
                sVar22 = 0x5a;
                if (uVar17 < 0x24) {
                  sVar22 = sVar24 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar22);
              if (uVar27 == 0) {
                sVar24 = 0x30;
              }
              else if (uVar27 < 10) {
                sVar24 = sVar26 + 0x30;
              }
              else {
                sVar24 = 0x5a;
                if (uVar27 < 0x24) {
                  sVar24 = sVar26 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar24);
              FUN_1400589c0(uVar9);
              iVar6 = local_f0;
            }
            param_1 = local_118;
          }
          FUN_14004ce60(&local_b8);
          lVar21 = local_d0;
          goto LAB_14007cd08;
        }
        break;
      case 10:
        if (*(int *)(lVar21 + 0x28) == 1) {
          uVar17 = *(int *)(lVar21 + 0x40) / 0x24;
          uVar27 = *(int *)(lVar21 + 0x40) % 0x24;
          if (*(int *)(lVar21 + 0x30) == 4) {
            uVar9 = 0x59;
          }
          else if (*(int *)(lVar21 + 0x30) == 5) {
            uVar9 = 0x5a;
          }
          else {
            uVar9 = 0x4e;
          }
          uVar12 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
          uVar12 = FUN_140056f10(uVar12,iVar6);
          uVar12 = FUN_140058700(uVar12,&DAT_14038abcc);
          uVar12 = FUN_140056f10(uVar12,uVar13);
          uVar12 = FUN_140058700(uVar12,&DAT_14038a888);
          uVar12 = FUN_140058700(uVar12,&DAT_140348cbc);
          uVar18 = *(int *)(lVar21 + 0x38) + 0x10;
          if (uVar18 == 0) {
            uVar18 = 0x30;
          }
          else {
            uVar2 = (undefined2)(uVar18 >> 0x10);
            if (uVar18 < 10) {
              uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x30);
            }
            else if (uVar18 < 0x24) {
              uVar18 = CONCAT22(uVar2,(short)uVar18 + 0x37);
            }
            else {
              uVar14 = 0x7a;
              if (uVar18 < 0x3e) {
                uVar14 = (short)*(int *)(lVar21 + 0x38) + 0x4d;
              }
              uVar18 = (uint)uVar14;
            }
          }
          uVar12 = FUN_14007ce40(uVar12,uVar18);
          uVar18 = *(uint *)(lVar21 + 0x3c);
          if (uVar18 == 0) {
            uVar18 = 0x30;
          }
          else if (uVar18 < 10) {
            uVar18 = CONCAT22((short)(uVar18 >> 0x10),(short)uVar18 + 0x30);
          }
          else {
            uVar14 = 0x5a;
            if (uVar18 < 0x24) {
              uVar14 = (short)uVar18 + 0x37;
            }
            uVar18 = (uint)uVar14;
          }
          uVar12 = FUN_14007ce40(uVar12,uVar18);
          if (uVar17 == 0) {
            sVar24 = 0x30;
          }
          else if (uVar17 < 10) {
            sVar24 = (short)uVar17 + 0x30;
          }
          else {
            sVar24 = 0x5a;
            if (uVar17 < 0x24) {
              sVar24 = (short)uVar17 + 0x37;
            }
          }
          uVar12 = FUN_14007ce40(uVar12,sVar24);
          if (uVar27 == 0) {
            sVar24 = 0x30;
          }
          else if (uVar27 < 10) {
            sVar24 = (short)uVar27 + 0x30;
          }
          else {
            sVar24 = 0x5a;
            if (uVar27 < 0x24) {
              sVar24 = (short)uVar27 + 0x37;
            }
          }
          uVar12 = FUN_14007ce40(uVar12,sVar24);
          uVar13 = FUN_14004b000(*(undefined4 *)(lVar21 + 0x34));
          uVar17 = (uint)uVar13;
          if (uVar17 == 0) {
            uVar13 = 0x30;
          }
          else if (uVar17 < 10) {
            uVar13 = CONCAT62((int6)((uVar13 & 0xffffffff) >> 0x10),
                              (short)(uVar13 & 0xffffffff) + 0x30);
          }
          else {
            uVar14 = 0x5a;
            if (uVar17 < 0x24) {
              uVar14 = (short)uVar13 + 0x37;
            }
            uVar13 = (ulonglong)uVar14;
          }
          uVar12 = FUN_14007ce40(uVar12,uVar13);
          uVar9 = FUN_14007ce40(uVar12,uVar9);
          FUN_14007ce40(uVar9,0x2c);
          param_1 = local_118;
          lVar16 = *(longlong *)(local_118 + 0x18) + 0x10;
          if (*(int *)(lVar21 + 0x44) == 0x7fffffff) {
            uVar9 = FUN_140058700(lVar16,&DAT_14038ac74);
          }
          else {
            uVar9 = FUN_140056f10(lVar16);
          }
          FUN_1400589c0(uVar9);
          plVar25 = *(longlong **)(lVar21 + 0x58);
          plVar23 = *(longlong **)(lVar21 + 0x60);
          if (plVar25 != plVar23) {
            do {
              if (plVar25[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar25[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              lVar16 = *plVar25;
              plVar8 = (longlong *)plVar25[1];
              local_90 = lVar16;
              local_88 = plVar8;
              if ((*(int *)(lVar16 + 0x50) != *(int *)(param_1 + 0x20)) &&
                 (*(int *)(lVar21 + 0x44) == 0)) {
                uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,L"@USETIL");
                uVar9 = FUN_140058700(uVar9,&DAT_140351350);
                uVar9 = FUN_140056f10(uVar9,*(undefined4 *)(lVar16 + 0x50));
                FUN_1400589c0(uVar9);
                *(undefined4 *)(param_1 + 0x20) = *(undefined4 *)(lVar16 + 0x50);
              }
              uVar17 = *(int *)(lVar16 + 0x40) / 0x24;
              uVar18 = *(int *)(lVar16 + 0x40) % 0x24;
              uVar9 = FUN_140058700(*(longlong *)(local_118 + 0x18) + 0x10,&DAT_1403484e0);
              uVar9 = FUN_140056f10(uVar9,*(int *)(lVar16 + 0x4c) - *(int *)(lVar21 + 0x4c));
              uVar9 = FUN_140058700(uVar9,&DAT_14038a88c);
              uVar9 = FUN_140058700(uVar9,&DAT_1403513b8);
              uVar27 = *(int *)(lVar16 + 0x38) + 0x10;
              if (uVar27 == 0) {
                uVar27 = 0x30;
              }
              else {
                uVar2 = (undefined2)(uVar27 >> 0x10);
                if (uVar27 < 10) {
                  uVar27 = CONCAT22(uVar2,(short)uVar27 + 0x30);
                }
                else if (uVar27 < 0x24) {
                  uVar27 = CONCAT22(uVar2,(short)uVar27 + 0x37);
                }
                else {
                  uVar14 = 0x7a;
                  if (uVar27 < 0x3e) {
                    uVar14 = (short)*(int *)(lVar16 + 0x38) + 0x4d;
                  }
                  uVar27 = (uint)uVar14;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,uVar27);
              uVar27 = *(uint *)(lVar16 + 0x3c);
              if (uVar27 == 0) {
                uVar27 = 0x30;
              }
              else if (uVar27 < 10) {
                uVar27 = CONCAT22((short)(uVar27 >> 0x10),(short)uVar27 + 0x30);
              }
              else {
                uVar14 = 0x5a;
                if (uVar27 < 0x24) {
                  uVar14 = (short)uVar27 + 0x37;
                }
                uVar27 = (uint)uVar14;
              }
              uVar9 = FUN_14007ce40(uVar9,uVar27);
              if (uVar17 == 0) {
                sVar24 = 0x30;
              }
              else if (uVar17 < 10) {
                sVar24 = (short)uVar17 + 0x30;
              }
              else {
                sVar24 = 0x5a;
                if (uVar17 < 0x24) {
                  sVar24 = (short)uVar17 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar24);
              if (uVar18 == 0) {
                sVar24 = 0x30;
              }
              else if (uVar18 < 10) {
                sVar24 = (short)uVar18 + 0x30;
              }
              else {
                sVar24 = 0x5a;
                if (uVar18 < 0x24) {
                  sVar24 = (short)uVar18 + 0x37;
                }
              }
              uVar9 = FUN_14007ce40(uVar9,sVar24);
              FUN_1400589c0(uVar9);
              if (plVar8 != (longlong *)0x0) {
                LOCK();
                plVar15 = plVar8 + 1;
                lVar16 = *plVar15;
                *(int *)plVar15 = (int)*plVar15 + -1;
                UNLOCK();
                if ((int)lVar16 == 1) {
                  (**(code **)*plVar8)(plVar8);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar8 + 0xc);
                  iVar6 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar6 == 1) {
                    (**(code **)(*plVar8 + 8))(plVar8);
                  }
                }
              }
              plVar25 = plVar25 + 2;
              param_1 = local_118;
            } while (plVar25 != plVar23);
            goto LAB_14007cd08;
          }
          goto LAB_14007cd0d;
        }
        break;
      case 0xb:
        uVar9 = FUN_140058700(*(longlong *)(param_1 + 0x18) + 0x10,&DAT_1403484e0);
        uVar9 = FUN_140056f10(uVar9,iVar6);
        uVar9 = FUN_140058700(uVar9,&DAT_14038abcc);
        uVar9 = FUN_140056f10(uVar9,uVar13);
        uVar9 = FUN_140058700(uVar9,&DAT_14038a888);
        uVar9 = FUN_140058700(uVar9,&DAT_1403513b8);
        FUN_1400589c0(uVar9);
      }
      if (*(int *)(lVar21 + 0x24) != 10) {
        FUN_14007b6c0(param_1,local_110,lVar21 + 0x58);
      }
      if (((local_110 != '\0') && (local_e0 == (longlong *)0x0)) &&
         (*(longlong *)(lVar21 + 0x60) - *(longlong *)(lVar21 + 0x58) >> 4 != 0)) {
        FUN_1400589c0(*(longlong *)(param_1 + 0x18) + 0x10);
      }
      if (plVar25 != (longlong *)0x0) {
        LOCK();
        plVar23 = plVar25 + 1;
        lVar21 = *plVar23;
        *(int *)plVar23 = (int)*plVar23 + -1;
        UNLOCK();
        if ((int)lVar21 == 1) {
          (**(code **)*plVar25)(plVar25);
          LOCK();
          piVar1 = (int *)((longlong)plVar25 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar25 + 8))(plVar25);
          }
        }
      }
      local_f8 = plVar8 + 2;
    } while (local_f8 != local_d8);
  }
  return;
}


=== FUN_14007ce40 14007ce40

longlong * FUN_14007ce40(longlong *param_1,short param_2)

{
  int iVar1;
  longlong *plVar2;
  longlong lVar3;
  short *psVar4;
  char cVar5;
  short sVar6;
  undefined8 uVar7;
  longlong lVar8;
  uint uVar9;
  char *pcVar10;
  longlong lVar11;
  uint uVar12;
  longlong *plVar13;
  undefined1 local_78 [16];
  undefined1 local_68 [48];
  
  uVar9 = 0;
  plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  plVar13 = param_1;
  if (plVar2 != (longlong *)0x0) {
    (**(code **)(*plVar2 + 8))();
  }
  lVar8 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar8 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar2 = *(longlong **)((longlong)*(int *)(lVar8 + 4) + 0x50 + (longlong)param_1);
    if ((plVar2 == (longlong *)0x0) || (plVar2 == param_1)) {
      cVar5 = true;
    }
    else {
      FUN_140033990(plVar2);
      lVar8 = *param_1;
      cVar5 = *(int *)((longlong)*(int *)(lVar8 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    cVar5 = false;
  }
  if ((bool)cVar5 == false) goto LAB_14007d062;
  lVar3 = *(longlong *)((longlong)*(int *)(lVar8 + 4) + 0x28 + (longlong)param_1);
  lVar11 = 0;
  if (1 < lVar3) {
    lVar11 = lVar3 + -1;
  }
  if ((*(uint *)((longlong)*(int *)(lVar8 + 4) + 0x18 + (longlong)param_1) & 0x1c0) == 0x40) {
LAB_14007cf71:
    plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
    if (*(longlong *)plVar2[8] == 0) {
LAB_14007cfa9:
      param_2 = (**(code **)(*plVar2 + 0x18))(plVar2,param_2);
    }
    else {
      iVar1 = *(int *)plVar2[0xb];
      if (iVar1 < 1) goto LAB_14007cfa9;
      *(int *)plVar2[0xb] = iVar1 + -1;
      psVar4 = *(short **)plVar2[8];
      *(short **)plVar2[8] = psVar4 + 1;
      *psVar4 = param_2;
    }
    if (param_2 == -1) {
      uVar9 = 4;
    }
  }
  else {
    while (uVar9 == 0) {
      if (lVar11 < 1) goto LAB_14007cf71;
      plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
      sVar6 = *(short *)((longlong)*(int *)(*param_1 + 4) + 0x58 + (longlong)param_1);
      if (*(longlong *)plVar2[8] == 0) {
LAB_14007cf3e:
        sVar6 = (**(code **)(*plVar2 + 0x18))(plVar2,sVar6);
      }
      else {
        iVar1 = *(int *)plVar2[0xb];
        if (iVar1 < 1) goto LAB_14007cf3e;
        *(int *)plVar2[0xb] = iVar1 + -1;
        psVar4 = *(short **)plVar2[8];
        *(short **)plVar2[8] = psVar4 + 1;
        *psVar4 = sVar6;
      }
      lVar11 = lVar11 + -1;
      uVar12 = 4;
      if (sVar6 != -1) {
        uVar12 = uVar9;
      }
      uVar9 = uVar12;
    }
  }
  while ((uVar9 == 0 && (0 < lVar11))) {
    plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
    sVar6 = *(short *)((longlong)*(int *)(*param_1 + 4) + 0x58 + (longlong)param_1);
    if (*(longlong *)plVar2[8] == 0) {
LAB_14007d017:
      sVar6 = (**(code **)(*plVar2 + 0x18))(plVar2,sVar6,plVar2,sVar6,plVar13,cVar5);
    }
    else {
      iVar1 = *(int *)plVar2[0xb];
      if (iVar1 < 1) goto LAB_14007d017;
      *(int *)plVar2[0xb] = iVar1 + -1;
      psVar4 = *(short **)plVar2[8];
      *(short **)plVar2[8] = psVar4 + 1;
      *psVar4 = sVar6;
    }
    lVar11 = lVar11 + -1;
    uVar12 = 4;
    if (sVar6 != -1) {
      uVar12 = uVar9;
    }
    uVar9 = uVar12;
  }
LAB_14007d062:
  *(undefined8 *)((longlong)*(int *)(*param_1 + 4) + 0x28 + (longlong)param_1) = 0;
  iVar1 = *(int *)(*param_1 + 4);
  uVar12 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar12 = 0;
  }
  uVar12 = uVar12 | uVar9 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar12;
  uVar12 = uVar12 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar12 != 0) {
    if ((uVar12 & 4) == 0) {
      pcVar10 = "ios_base::failbit set";
      if ((uVar12 & 2) == 0) {
        pcVar10 = "ios_base::eofbit set";
      }
    }
    else {
      pcVar10 = "ios_base::badbit set";
    }
    uVar7 = FUN_140038c40(local_78,1);
    FUN_140038a90(local_68,pcVar10,uVar7);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_68,&DAT_1403ea6f8);
  }
  cVar5 = __uncaught_exception();
  if (cVar5 == '\0') {
    FUN_140033af0(param_1);
  }
  plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar2 != (longlong *)0x0) {
    (**(code **)(*plVar2 + 0x10))();
  }
  return param_1;
}


=== FUN_14007d130 14007d130

longlong * FUN_14007d130(longlong *param_1)

{
  int iVar1;
  longlong *plVar2;
  short *psVar3;
  char cVar4;
  short sVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  longlong lVar9;
  uint uVar10;
  char *pcVar11;
  longlong lVar12;
  longlong lVar13;
  uint uVar14;
  bool bVar15;
  undefined1 *local_res18;
  undefined1 local_78 [8];
  longlong *local_70;
  undefined1 local_68 [48];
  
  local_res18 = &DAT_14038ac70;
  uVar10 = 0;
  lVar13 = 1;
  lVar12 = *(longlong *)((longlong)*(int *)(*param_1 + 4) + 0x28 + (longlong)param_1);
  if (lVar12 < 2) {
    lVar12 = 0;
  }
  else {
    lVar12 = lVar12 + -1;
  }
  plVar6 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar6 != (longlong *)0x0) {
    (**(code **)(*plVar6 + 8))();
  }
  lVar9 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar6 = *(longlong **)((longlong)*(int *)(lVar9 + 4) + 0x50 + (longlong)param_1);
    if ((plVar6 == (longlong *)0x0) || (plVar6 == param_1)) {
      bVar15 = true;
    }
    else {
      FUN_140033990(plVar6);
      lVar9 = *param_1;
      bVar15 = *(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    bVar15 = false;
  }
  if (bVar15) {
    local_70 = *(longlong **)
                (*(longlong *)((longlong)*(int *)(lVar9 + 4) + 0x40 + (longlong)param_1) + 8);
    (**(code **)(*local_70 + 8))();
    plVar6 = (longlong *)FUN_1400469d0(local_78);
    if ((local_70 != (longlong *)0x0) &&
       (puVar7 = (undefined8 *)(**(code **)(*local_70 + 0x10))(), puVar7 != (undefined8 *)0x0)) {
      (**(code **)*puVar7)(puVar7);
    }
    if ((*(uint *)((longlong)*(int *)(*param_1 + 4) + 0x18 + (longlong)param_1) & 0x1c0) != 0x40) {
      for (; 0 < lVar12; lVar12 = lVar12 + -1) {
        plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
        sVar5 = *(short *)((longlong)*(int *)(*param_1 + 4) + 0x58 + (longlong)param_1);
        if (*(longlong *)plVar2[8] == 0) {
LAB_14007d2a3:
          sVar5 = (**(code **)(*plVar2 + 0x18))(plVar2);
        }
        else {
          iVar1 = *(int *)plVar2[0xb];
          if (iVar1 < 1) goto LAB_14007d2a3;
          *(int *)plVar2[0xb] = iVar1 + -1;
          psVar3 = *(short **)plVar2[8];
          *(short **)plVar2[8] = psVar3 + 1;
          *psVar3 = sVar5;
        }
        if (sVar5 == -1) {
          uVar10 = 4;
          break;
        }
      }
    }
    do {
      if (uVar10 != 0) goto LAB_14007d3d7;
      if (lVar13 < 1) goto LAB_14007d373;
      plVar2 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
      sVar5 = (**(code **)(*plVar6 + 0x60))(plVar6,*local_res18);
      if (*(longlong *)plVar2[8] == 0) {
LAB_14007d33d:
        sVar5 = (**(code **)(*plVar2 + 0x18))(plVar2);
      }
      else {
        iVar1 = *(int *)plVar2[0xb];
        if (iVar1 < 1) goto LAB_14007d33d;
        *(int *)plVar2[0xb] = iVar1 + -1;
        psVar3 = *(short **)plVar2[8];
        *(short **)plVar2[8] = psVar3 + 1;
        *psVar3 = sVar5;
      }
      lVar13 = lVar13 + -1;
      local_res18 = local_res18 + 1;
      uVar14 = 4;
      if (sVar5 != -1) {
        uVar14 = uVar10;
      }
      uVar10 = uVar14;
    } while( true );
  }
  uVar10 = 4;
LAB_14007d40d:
  iVar1 = *(int *)(*param_1 + 4);
  uVar14 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar14 = 0;
  }
  uVar14 = uVar14 | uVar10 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar14;
  uVar14 = uVar14 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar14 == 0) {
    cVar4 = __uncaught_exception();
    if (cVar4 == '\0') {
      FUN_140033af0(param_1);
    }
    plVar6 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
    if (plVar6 != (longlong *)0x0) {
      (**(code **)(*plVar6 + 0x10))();
    }
    return param_1;
  }
  if ((uVar14 & 4) == 0) {
    pcVar11 = "ios_base::failbit set";
    if ((uVar14 & 2) == 0) {
      pcVar11 = "ios_base::eofbit set";
    }
  }
  else {
    pcVar11 = "ios_base::badbit set";
  }
  uVar8 = FUN_140038c40(local_78,1);
  FUN_140038a90(local_68,pcVar11,uVar8);
                    /* WARNING: Subroutine does not return */
  FUN_14029eaf4(local_68,&DAT_1403ea6f8);
LAB_14007d373:
  if (lVar12 < 1) goto LAB_14007d3d7;
  plVar6 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  sVar5 = *(short *)((longlong)*(int *)(*param_1 + 4) + 0x58 + (longlong)param_1);
  if (*(longlong *)plVar6[8] == 0) {
LAB_14007d3b6:
    sVar5 = (**(code **)(*plVar6 + 0x18))(plVar6);
  }
  else {
    iVar1 = *(int *)plVar6[0xb];
    if (iVar1 < 1) goto LAB_14007d3b6;
    *(int *)plVar6[0xb] = iVar1 + -1;
    psVar3 = *(short **)plVar6[8];
    *(short **)plVar6[8] = psVar3 + 1;
    *psVar3 = sVar5;
  }
  if (sVar5 == -1) {
    uVar10 = 4;
    goto LAB_14007d3d7;
  }
  lVar12 = lVar12 + -1;
  goto LAB_14007d373;
LAB_14007d3d7:
  *(undefined8 *)((longlong)*(int *)(*param_1 + 4) + 0x28 + (longlong)param_1) = 0;
  goto LAB_14007d40d;
}


